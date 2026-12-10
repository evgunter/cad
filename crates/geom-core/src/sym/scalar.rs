//! **The symbolic scalar, and the one function that makes its numbers**
//! (`crates/geom-core/README.md` EX2).
//!
//! A [`Sym`](crate::sym::Sym)'s number is its node evaluated at `T`
//! under the run's inputs. The inputs are leaves whose number comes from
//! outside: a parameter, an opaque value, the free variable. Every other
//! number is made by [`number`](crate::sym::scalar::number) (or, for an
//! op that makes two at once, `pair`) from the op, its payload and its
//! operands' numbers, and re-valuation
//! ([`evaluate`](crate::sym::point::evaluate)) calls the same function.
//!
//! A posed reading of [`Real`](crate::Real) (one that is more than one
//! operation: `difference_dot`, `harmonic_belly`, `quartic_sign_algebra`,
//! `sin_of_a_twelfth`) is a
//! [`SymOp::Reading`](crate::sym::SymOp::Reading) node: its payload names
//! the reading ([`Posed`](crate::sym::scalar::Posed)), its one child is
//! the plain formula's node (the real the algebra reads, so every walk
//! over the expression looks through to it), and its operands are held
//! in the node table as [`SymOp::Group`](crate::sym::SymOp::Group)
//! entries, which no expression walk reads.

use super::{Session, SymId, SymNode, SymOp, intern, mint};
use crate::real::Real;
use crate::spline::SpanLocate;

/// **The symbolic tier's lane scalar**: a number and a handle into the
/// expression DAG, the number being the node evaluated at `T` under the
/// run's inputs (EX2, module docs).
///
/// Each [`Real`] operation numbers its node by the function `T`'s own
/// run calls, so a `Sym<T>` run's numbers are a `T` run's bit for bit.
/// Only [`crate::Decide::sign_within`] behaves differently, and only in
/// the one direction E12 sanctions: a margin whose expression is
/// identically zero answers `Zero` without consulting the enclosure.
///
/// The fields are private to this module, so outside it a node is paired
/// only with the number [`number`] makes for it or an input's. Inside it
/// the pairs written by hand are the named exceptions, each with its
/// reason: [`Sym::meeting`] (`meet_readings`), [`Sym::identity_over_free`]
/// (`free_identity`), and the change-of-scalar lift [`Sym::lifted`].
/// What an input's number is, is its caller's: [`Sym::param`] binds one
/// symbol at whatever value each call is handed
/// (`work/sym/a-parameter-symbol-can-be-bound-at-two-values-in-one-run.md`),
/// and an opaque minted before a session can share a node with one the
/// session mints
/// (`work/sym/an-opaque-minted-before-a-session-shares-a-name-with-the-sessions-first.md`).
///
/// `Copy`, because the handle is an id and evaluation code is
/// arithmetic-dense (the same reason [`Real`] demands it).
#[derive(Clone, Copy, Debug)]
pub struct Sym<T> {
    value: T,
    node: SymId,
}

/// **Which posed reading a [`SymOp::Reading`] node is**: its payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Posed {
    /// [`Real::difference_dot`] over `q`, `o`, `n` (nine operands).
    DifferenceDot = 1,
    /// [`Real::harmonic_belly`] over the stored curve's thirteen scalars
    /// ([`crate::StoredHarmonic::map`]'s order), then `o` and `n`.
    HarmonicBelly = 2,
    /// [`Real::quartic_sign_algebra`]'s `Δ` over `p`, `q̂`, `s`.
    QuarticDisc = 3,
    /// [`Real::quartic_sign_algebra`]'s `D` over `p`, `q̂`, `s`.
    QuarticDepth = 4,
    /// [`Real::sin_of_a_twelfth`], over nothing.
    SinOfATwelfth = 5,
}

impl Posed {
    fn of(payload: u64) -> Option<Self> {
        [
            Self::DifferenceDot,
            Self::HarmonicBelly,
            Self::QuarticDisc,
            Self::QuarticDepth,
            Self::SinOfATwelfth,
        ]
        .into_iter()
        .find(|p| *p as u64 == payload)
    }
}

/// **The entries that make two numbers at once**, each output its own
/// node.
#[derive(Clone, Copy)]
enum Pair {
    /// [`Real::sin_cos`]: `Sin` and `Cos`.
    SinCos,
    /// [`Real::quartic_sign_algebra`]: `Δ` and `D`.
    Quartic,
}

fn pair<T: Real>(entry: Pair, x: &[T]) -> [T; 2] {
    match entry {
        Pair::SinCos => {
            let (s, c) = x[0].sin_cos();
            [s, c]
        }
        Pair::Quartic => T::quartic_sign_algebra(x[0], x[1], x[2]),
    }
}

/// **The one valuation**: the number a node of `op` and `payload` makes
/// from its operands' numbers `x` (a [`SymOp::Reading`]'s operands are
/// its group's, [`operands`]). `None` for an input, whose number comes
/// from outside (a parameter, an opaque value, the free variable), for
/// a hull, whose number is a function of its operands' enclosures and
/// not of their reals ([`Sym::hull`]), and for a group, which is no
/// number.
pub(super) fn number<T: Real>(op: SymOp, payload: u64, x: &[T]) -> Option<T> {
    Some(match op {
        SymOp::Param | SymOp::Opaque | SymOp::Free | SymOp::Hull | SymOp::Group => return None,
        SymOp::Lit => T::from_f64(f64::from_bits(payload)),
        SymOp::Pi => T::pi(),
        SymOp::Add => x[0] + x[1],
        SymOp::Sub => x[0] - x[1],
        SymOp::Mul => x[0] * x[1],
        SymOp::Quotient => x[0] / x[1],
        SymOp::Neg => -x[0],
        SymOp::Powi => x[0].powi(payload as u32 as i32),
        SymOp::Sqrt => x[0].sqrt(),
        SymOp::Abs => x[0].abs(),
        SymOp::Sin => pair(Pair::SinCos, x)[0],
        SymOp::Cos => pair(Pair::SinCos, x)[1],
        SymOp::Tan => x[0].tan(),
        SymOp::Asin => x[0].asin(),
        SymOp::Acos => x[0].acos(),
        SymOp::Atan => x[0].atan(),
        SymOp::Floor => x[0].floor(),
        SymOp::LessSin => x[0].less_sin(),
        SymOp::Atan2 => x[0].atan2(x[1]),
        SymOp::Min => x[0].min(x[1]),
        SymOp::Max => x[0].max(x[1]),
        SymOp::Copysign => x[0].copysign(x[1]),
        SymOp::Select => x[0].select_le_zero(x[1], x[2]),
        SymOp::Reading => match Posed::of(payload)? {
            Posed::DifferenceDot => {
                let v = |i: usize| [x[i], x[i + 1], x[i + 2]];
                T::difference_dot(v(0), v(3), v(6))
            }
            Posed::HarmonicBelly => {
                let v = |i: usize| [x[i], x[i + 1], x[i + 2]];
                let curve = crate::StoredHarmonic {
                    at: v(0),
                    axis: v(3),
                    u_ref: v(6),
                    semi: (x[9], x[10]),
                    phase: (x[11], x[12]),
                };
                T::harmonic_belly(curve, v(13), v(16))
            }
            Posed::QuarticDisc => pair(Pair::Quartic, x)[0],
            Posed::QuarticDepth => pair(Pair::Quartic, x)[1],
            Posed::SinOfATwelfth => T::sin_of_a_twelfth(),
        },
    })
}

/// **The ids a node's number is made from**, in [`number`]'s order: its
/// children, or a [`SymOp::Reading`]'s grouped operands. `None` where a
/// group entry is in no table this session reads.
pub(super) fn operands(sess: &Session, n: &SymNode) -> Option<Operands> {
    if n.op != SymOp::Reading {
        return Some(Operands::Kids(*n));
    }
    let mut out = Vec::new();
    let mut at = n.kids[1];
    while at != SymId::UNRECORDED {
        let g = sess.node_of(at)?;
        debug_assert_eq!(g.op, SymOp::Group, "a reading's operands are a group");
        let left = g.payload as usize;
        if left <= 3 {
            out.extend_from_slice(&g.kids[..left]);
            break;
        }
        out.extend_from_slice(&g.kids[..2]);
        at = g.kids[2];
    }
    Some(Operands::Grouped(out))
}

/// [`operands`]' answer: a node's own children, or a reading's group.
pub(super) enum Operands {
    Kids(SymNode),
    Grouped(Vec<SymId>),
}

impl Operands {
    pub(super) fn ids(&self) -> &[SymId] {
        match self {
            Self::Kids(n) => n.kids(),
            Self::Grouped(ids) => ids,
        }
    }
}

/// The group entry holding `ids`: three to an entry, or two and the
/// entry holding the rest; its payload is how many it holds in all.
fn group(ids: &[SymId]) -> SymId {
    if ids.is_empty() {
        return SymId::UNRECORDED;
    }
    let mut kids = [SymId::UNRECORDED; 3];
    if ids.len() <= 3 {
        kids[..ids.len()].copy_from_slice(ids);
    } else {
        kids[..2].copy_from_slice(&ids[..2]);
        kids[2] = group(&ids[2..]);
    }
    intern(SymNode {
        op: SymOp::Group,
        payload: ids.len() as u64,
        kids,
    })
}

impl<T: Copy> Sym<T> {
    /// The number: this value's node evaluated at `T`.
    #[must_use]
    pub fn value(self) -> T {
        self.value
    }
}

impl<T> Sym<T> {
    /// This value's DAG node.
    #[must_use]
    pub fn node(self) -> SymId {
        self.node
    }

    /// A value carrying NO tracked expression: **its own fresh
    /// indeterminate**, so its form is an unknown and every decision
    /// that depends on it is the numeric one.
    ///
    /// The door for a lane that legitimately has no expression to track
    /// — a bracket handed back by an engine that ran at another scalar
    /// — where fabricating a node would claim an algebraic relationship
    /// that was never computed.
    ///
    /// **Each call mints a DIFFERENT unknown, and that is the whole
    /// point.** Two untracked reals are two unknowns: `x` and `y` with
    /// nothing known about either. If they shared an id they would be
    /// one unknown, `x − x` would be the zero polynomial, and
    /// `opaque(1.0) − opaque(2.0)` would decide `Zero` — a theorem
    /// about two values that are not equal. They are also never keyed
    /// by the VALUE: two enclosures that happen to be bit-equal are
    /// still two separate reals, and keying by bits would say they are
    /// one.
    ///
    /// What separates them is the name each is minted under: the mint
    /// scope open on this thread and the value's ordinal there.
    /// [`mint`] argues why no two values a form can meet share one, and
    /// why the name is the same under every schedule and in every
    /// replay (D9).
    #[must_use]
    pub fn opaque(value: T) -> Self {
        let (scope, ordinal) = mint::take();
        #[cfg(feature = "sym-profile-testing")]
        super::profile::record_opaque(super::indet_opaque(scope, ordinal));
        Self {
            value,
            node: intern(SymNode::opaque(scope, ordinal)),
        }
    }

    /// A value bound as the document PARAMETER `symbol` — the one door
    /// that introduces an indeterminate. No bracket is recorded, so the
    /// decision read ([`super::signed`]) can certify no decision over
    /// this parameter; a caller holding the box's bounds uses
    /// [`Self::param_over`].
    #[must_use]
    pub fn param(symbol: super::ParamSymbol, value: T) -> Self {
        Self {
            value,
            node: intern(SymNode {
                op: SymOp::Param,
                payload: symbol.0,
                kids: [SymId::UNRECORDED; 3],
            }),
        }
    }

    /// The free variable of a limb identity ([`SymOp::Free`]), at `at`.
    pub(super) fn free(at: T) -> Self {
        Self {
            value: at,
            node: intern(SymNode {
                op: SymOp::Free,
                payload: 0,
                kids: [SymId::UNRECORDED; 3],
            }),
        }
    }

    /// **The change-of-scalar lift**: the same node, its number mapped
    /// by `f` ([`Real::without_tangent`], a view's map). The node is
    /// read at the new scalar by `f`, not by [`number`].
    pub(super) fn lifted<U>(self, f: impl FnOnce(T) -> U) -> Sym<U> {
        Sym {
            value: f(self.value),
            node: self.node,
        }
    }
}

impl<T: Real> Sym<T> {
    /// Interns `node`, numbered `value`. Private: every caller hands it
    /// a number [`number`] or [`pair`] made for that node.
    fn minted(node: SymNode, value: T) -> Self {
        Self {
            value,
            node: intern(node),
        }
    }

    /// **The one door for a node with children**: `op` over `operands`,
    /// numbered by [`number`].
    ///
    /// # Panics
    ///
    /// `N` is not `op`'s arity (a debug assertion), or `op` is an input.
    pub(super) fn of<const N: usize>(op: SymOp, payload: u64, operands: [Self; N]) -> Self {
        debug_assert!(
            N == op.arity() && N <= 3,
            "{op:?} takes {} operands",
            op.arity()
        );
        let value = operands.map(|x| x.value);
        let mut kids = [SymId::UNRECORDED; 3];
        for (k, x) in kids.iter_mut().zip(operands) {
            *k = x.node;
        }
        let Some(value) = number(op, payload, &value) else {
            unreachable!("{op:?} is an input, numbered by no operands")
        };
        Self::minted(SymNode { op, payload, kids }, value)
    }

    /// The literal `x`, numbered `T::from_f64(x)` ([`SymNode::literal`]).
    pub(super) fn literal(x: f64) -> Self {
        Self::of(SymOp::Lit, x.to_bits(), [])
    }

    /// **A posed reading**: the node of `posed` over the plain formula's
    /// `plain`, numbered by [`number`] over `operands`.
    pub(super) fn reading(posed: Posed, plain: Self, operands: &[Self]) -> Self {
        let values: Vec<T> = operands.iter().map(|x| x.value).collect();
        let Some(value) = number(SymOp::Reading, posed as u64, &values) else {
            unreachable!("every posed reading is numbered")
        };
        Self::minted(Self::reading_node(posed, plain, operands), value)
    }

    fn reading_node(posed: Posed, plain: Self, operands: &[Self]) -> SymNode {
        let ids: Vec<SymId> = operands.iter().map(|x| x.node).collect();
        SymNode {
            op: SymOp::Reading,
            payload: posed as u64,
            kids: [plain.node, group(&ids), SymId::UNRECORDED],
        }
    }

    /// `Sin` and `Cos` of `self`, both numbered by one [`Real::sin_cos`].
    pub(super) fn sin_cos_pair(self) -> (Self, Self) {
        let [s, c] = pair(Pair::SinCos, &[self.value]);
        let node = |op| SymNode {
            op,
            payload: 0,
            kids: [self.node, SymId::UNRECORDED, SymId::UNRECORDED],
        };
        (
            Self::minted(node(SymOp::Sin), s),
            Self::minted(node(SymOp::Cos), c),
        )
    }

    /// The quartic's `Δ` and `D` over the plain formulas' `plain`, both
    /// numbered by one [`Real::quartic_sign_algebra`].
    pub(super) fn quartic_pair(operands: [Self; 3], plain: [Self; 2]) -> [Self; 2] {
        let [disc, depth] = pair(Pair::Quartic, &operands.map(|x| x.value));
        [
            Self::minted(
                Self::reading_node(Posed::QuarticDisc, plain[0], &operands),
                disc,
            ),
            Self::minted(
                Self::reading_node(Posed::QuarticDepth, plain[1], &operands),
                depth,
            ),
        ]
    }

    /// **Named exception: the meet of two readings** ([`Real::meet_readings`]).
    /// The number is `T`'s meet of `first`'s and `second`'s, the node
    /// `first`'s: at `Sym<Interval>` the intersection, a tighter
    /// enclosure of `first`'s real than its node's evaluation and still
    /// an enclosure of it; at `Sym<f64>` `first`'s number alone. A node of
    /// its own would differ between the `f64` and `Interval` runs, so
    /// the meet is not an entry of [`number`]. `second` is built only
    /// where `T` meets, and must mint nothing there, or names would
    /// differ between the two scalars: a debug assertion holds it.
    pub(super) fn meeting(first: Self, second: impl FnOnce() -> Self) -> Self {
        let value = T::meet_readings(first.value, || {
            let before = mint::place();
            let second = second().value;
            debug_assert!(
                mint::place() == before,
                "meet_readings: the second reading minted a name"
            );
            second
        });
        Self {
            value,
            node: first.node,
        }
    }

    /// **Named exception: a limb identity** ([`crate::Decide::free_identity`]).
    /// The number is `self`'s, the node the identity's, built over a
    /// free variable ([`SymOp::Free`]) minted at the value the caller
    /// reads the carrier at; the identity's own number is discarded,
    /// because the margin's reading is the caller's and not the
    /// identity's evaluation over the box
    /// (`work/sym/free-identity-is-two-expressions-in-one-scalar.md`).
    pub(super) fn identity_over_free(
        self,
        identity: impl FnOnce(&dyn Fn(Self) -> Self) -> Self,
    ) -> Self {
        let free = |at: Self| Self::free(at.value);
        Self {
            value: self.value,
            node: identity(&free).node,
        }
    }
}

impl<T: SpanLocate> Sym<T> {
    /// **The enclosure hull** ([`SymOp::Hull`]): numbered by
    /// [`SpanLocate::enclosure_hull`] of its operands' numbers, a function
    /// of their enclosures and not of the reals they stand for, so
    /// re-valuation declines it ([`number`]).
    pub(super) fn hull(self, other: Self) -> Self {
        Self::minted(
            SymNode {
                op: SymOp::Hull,
                payload: 0,
                kids: [self.node, other.node, SymId::UNRECORDED],
            },
            self.value.enclosure_hull(other.value),
        )
    }
}

/// **The posed readings over two scalars `x`, `y`**, each where its
/// digits and its plain formula's part: the rows that check a reading's
/// node re-values to its number (`point`, `revalue`) read them.
#[cfg(test)]
pub(super) mod readings {
    use crate::real::{Real, StoredHarmonic, plain_difference_dot, plain_harmonic_belly};

    fn c<T: Real>(v: f64) -> T {
        T::from_f64(v)
    }

    /// A point far along a plane from its stored origin.
    pub(in crate::sym) fn difference_dot<T: Real>(x: T, y: T) -> T {
        let (q, o, n) = far(x, y);
        T::difference_dot(q, o, n)
    }

    pub(in crate::sym) fn plain_dot<T: Real>(x: T, y: T) -> T {
        let (q, o, n) = far(x, y);
        plain_difference_dot(q, o, n)
    }

    fn far<T: Real>(x: T, y: T) -> ([T; 3], [T; 3], [T; 3]) {
        (
            [c::<T>(3e7) + x, c::<T>(-4e7) + y, c(0.25)],
            [c(3e7), c(-4e7), c(0.5)],
            [c::<T>(0.6) * y, c::<T>(0.8) * y, x],
        )
    }

    /// A far-centred arc grazing a plane.
    pub(in crate::sym) fn harmonic_belly<T: Real>(x: T, y: T) -> T {
        let (curve, o, n) = graze(x, y);
        T::harmonic_belly(curve, o, n)
    }

    pub(in crate::sym) fn plain_belly<T: Real>(x: T, y: T) -> T {
        let (curve, o, n) = graze(x, y);
        plain_harmonic_belly(curve, o, n)
    }

    fn graze<T: Real>(x: T, y: T) -> (StoredHarmonic<T>, [T; 3], [T; 3]) {
        let curve = StoredHarmonic {
            at: [c::<T>(1e6) + x, c(0.0), c(0.0)],
            axis: [c(0.0), c(0.0), c(1.0)],
            u_ref: [c(1.0), c(0.0), c(0.0)],
            semi: (c::<T>(1e6) * y, c(1e6)),
            phase: (c(0.0), c(0.0)),
        };
        (curve, [c(2e6), c(0.0), c(0.0)], [c(1.0), c(0.0), c(0.0)])
    }

    /// A quartic near a repeated root: `(y² − 1)²` with `x` mixed in.
    fn near_double<T: Real>(x: T, y: T) -> [T; 3] {
        let tiny = c::<T>(1e-9);
        [
            c::<T>(-2.0) + tiny * x,
            tiny * y,
            c::<T>(1.0) + tiny * x * y,
        ]
    }

    pub(in crate::sym) fn quartic_disc<T: Real>(x: T, y: T) -> T {
        let [p, q, s] = near_double(x, y);
        T::quartic_sign_algebra(p, q, s)[0]
    }

    pub(in crate::sym) fn quartic_depth<T: Real>(x: T, y: T) -> T {
        let [p, q, s] = near_double(x, y);
        T::quartic_sign_algebra(p, q, s)[1]
    }

    pub(in crate::sym) fn plain_disc<T: Real>(x: T, y: T) -> T {
        let [p, q, s] = near_double(x, y);
        crate::real::plain_quartic_sign_algebra(p, q, s)[0]
    }

    pub(in crate::sym) fn plain_depth<T: Real>(x: T, y: T) -> T {
        let [p, q, s] = near_double(x, y);
        crate::real::plain_quartic_sign_algebra(p, q, s)[1]
    }

    pub(in crate::sym) fn sin_of_a_twelfth<T: Real>(x: T, _: T) -> T {
        T::sin_of_a_twelfth() * x
    }

    pub(in crate::sym) fn plain_twelfth<T: Real>(x: T, _: T) -> T {
        (T::tau() / c(12.0)).sin_cos().0 * x
    }

    /// `τ`, which a `Sym` spells `2·π`: exact, so no reading.
    pub(in crate::sym) fn tau<T: Real>(x: T, _: T) -> T {
        T::tau() * x
    }
}

/// Review lane r2's probes (not for merge).
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic, clippy::float_cmp)]
mod r2_probe {
    use super::Sym;
    use crate::dual::Dual;
    use crate::interval::Interval;
    use crate::real::Real;
    use crate::sym::revalue::revalue;
    use crate::sym::{ParamSymbol, SymBudget, with_session};

    fn ib(x: Interval) -> (u64, u64, u8) {
        x.repr_bits()
    }
    fn db(x: Dual<f64>) -> (u64, u64) {
        (x.value.to_bits(), x.deriv.to_bits())
    }
    fn dib(x: Dual<Interval>) -> ((u64, u64, u8), (u64, u64, u8)) {
        (ib(x.value), ib(x.deriv))
    }
    const B: SymBudget = SymBudget {
        max_terms: 4096,
        max_degree: 64,
    };

    /// tau, zero, one, pi, sin_of_a_twelfth: `Sym<T>`'s number is `T`'s, bits and
    /// decoration, at f64, Interval, Dual<f64>, Dual<Interval>, in and out of a session.
    #[test]
    fn constants_are_ts_bits_at_every_scalar() {
        for inside in [false, true] {
            let run = || {
                assert_eq!(Sym::<f64>::tau().value().to_bits(), f64::tau().to_bits());
                assert_eq!(Sym::<f64>::zero().value().to_bits(), f64::zero().to_bits());
                assert_eq!(Sym::<f64>::one().value().to_bits(), f64::one().to_bits());
                assert_eq!(
                    Sym::<f64>::sin_of_a_twelfth().value().to_bits(),
                    f64::sin_of_a_twelfth().to_bits()
                );
                assert_eq!(ib(Sym::<Interval>::tau().value()), ib(Interval::tau()));
                assert_eq!(ib(Sym::<Interval>::pi().value()), ib(Interval::pi()));
                assert_eq!(ib(Sym::<Interval>::zero().value()), ib(Interval::zero()));
                assert_eq!(ib(Sym::<Interval>::one().value()), ib(Interval::one()));
                assert_eq!(
                    ib(Sym::<Interval>::sin_of_a_twelfth().value()),
                    ib(Interval::sin_of_a_twelfth())
                );
                assert_eq!(db(Sym::<Dual<f64>>::tau().value()), db(Dual::<f64>::tau()));
                assert_eq!(
                    db(Sym::<Dual<f64>>::zero().value()),
                    db(Dual::<f64>::zero())
                );
                assert_eq!(db(Sym::<Dual<f64>>::one().value()), db(Dual::<f64>::one()));
                assert_eq!(
                    dib(Sym::<Dual<Interval>>::tau().value()),
                    dib(Dual::<Interval>::tau())
                );
                assert_eq!(
                    dib(Sym::<Dual<Interval>>::zero().value()),
                    dib(Dual::<Interval>::zero())
                );
            };
            if inside {
                with_session(B, run);
            } else {
                run();
            }
        }
    }

    /// chosen_point at Sym<Interval> numbers its literal as Interval's chosen point.
    #[test]
    fn chosen_point_is_intervals_bits() {
        for (lo, hi) in [
            (0.1, 0.7),
            (-3.0, 1e-9),
            (-0.0, 0.0),
            (-1e300, 1e300),
            (1.0, 1.0),
        ] {
            let want = Interval::from_bounds(lo, hi).chosen_point();
            let got = with_session(B, || {
                Sym::opaque(Interval::from_bounds(lo, hi))
                    .chosen_point()
                    .value()
            })
            .0;
            assert_eq!(ib(got), ib(want), "[{lo}, {hi}]");
        }
    }

    /// Division's number is `a / b` at every scalar, tangents and decorations included.
    #[test]
    fn division_is_ts_quotient() {
        let a = Dual {
            value: 0.3,
            deriv: 1.7,
        };
        let b = Dual {
            value: 0.7,
            deriv: -0.2,
        };
        let got = with_session(B, || (Sym::opaque(a) / Sym::opaque(b)).value()).0;
        assert_eq!(db(got), db(a / b));
        let (ia, ibb) = (
            Interval::from_bounds(0.1, 0.3),
            Interval::from_bounds(0.7, 1.1),
        );
        let got = with_session(B, || (Sym::opaque(ia) / Sym::opaque(ibb)).value()).0;
        assert_eq!(ib(got), ib(ia / ibb));
        let got = with_session(B, || (Sym::opaque(0.1_f64) / Sym::opaque(0.7_f64)).value()).0;
        assert_eq!(got.to_bits(), (0.1_f64 / 0.7).to_bits());
    }
}
