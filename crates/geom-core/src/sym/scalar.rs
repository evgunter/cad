//! **The symbolic scalar, and the one function that makes its numbers**
//! (`crates/geom-core/README.md` EX2).
//!
//! A [`Sym`](crate::sym::Sym)'s number is its node evaluated at `T`
//! under the run's inputs. The inputs are leaves whose number comes from
//! outside: a parameter, an opaque value, the free variable. Every other
//! number is made by [`number`](crate::sym::scalar::number) (or, for an
//! op that makes two at once, `pair`) from the op, its payload and its
//! operands' numbers, and re-valuation
//! ([`evaluate`](crate::sym::point::evaluate)) calls the same function;
//! the named exceptions, each with its reason, are listed on
//! [`Sym`](crate::sym::Sym).
//!
//! A posed reading of [`Real`](crate::Real) (one that is more than one
//! operation: `difference_dot`, `harmonic_belly`, `quartic_sign_algebra`,
//! `sin_of_a_twelfth`, `nearest_rotation`, `nearest_unit`, `unit_along`,
//! `cross_of_units`, `meet_of_planes`) is a
//! [`SymOp::Reading`](crate::sym::SymOp::Reading) node: its payload names
//! the reading ([`Posed`](crate::sym::scalar::Posed)), its one child is
//! the plain formula's node (the real the algebra reads, so every walk
//! over the expression looks through to it), and its operands are held
//! in the node table as [`SymOp::Group`](crate::sym::SymOp::Group)
//! entries, which no expression walk reads.

use super::resting::Rests;
use super::{Session, SymId, SymNode, SymOp, intern, mint};
use crate::predicate::{Against, Decide, MarginDiag, OpenSign, SettledSign};
use crate::real::{Real, StoredHarmonic};
use crate::spline::SpanLocate;

/// **The symbolic tier's lane scalar**: a number and a handle into the
/// expression DAG, the number being the node evaluated at `T` under the
/// run's inputs (EX2, module docs).
///
/// Each [`Real`] operation numbers its node by the function `T`'s own
/// run calls, so a `Sym<T>` run's numbers are a `T` run's bit for bit.
/// What is read of a value differs, in two ways (E12): a margin whose
/// expression is identically zero answers `Zero` without consulting the
/// enclosure, and over a box a value that moves is read through its
/// expression (the read door, [`super::read`]): its ends and its
/// validity are its number's enclosure met with its expression's, and a
/// margin the number leaves undecided or reads as invalid is read there.
///
/// The fields are private to this module, so a node is paired only with
/// the number [`number`] makes for it, an input's, or one of the named
/// exceptions here, each with its reason: [`Sym::meeting`]
/// (`meet_readings`), the limb identity of `free_identity` (this module's
/// `Decide` impl), the change of scalar to the value part
/// ([`Sym::tangentless`]), and the enclosure hull ([`Sym::hull`],
/// numbered by [`SpanLocate::enclosure_hull`], which re-valuation
/// declines).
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
    rests: Rests,
    number_of: NumberOf,
}

/// **Which real a value's number is a reading of.** Every other value's
/// number and node are two readings of one real, and what meets, checks or
/// compares them rests on that. [`crate::Decide::free_identity`] makes the
/// one pair that is not: its number bounds a real, and its node is an
/// expression whose vanishing would prove that real zero. As an enclosure
/// the node then says nothing of the number: a bound `[0, a]` on `|h|`
/// beside `h` over `[−a, 0]` shares 0 alone with it, and neither is 0.
///
/// The state is the door's mark and no reading of the expression, so an
/// identity that never uses its free variable, or whose variable cancels,
/// is marked as any other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NumberOf {
    /// Its node's.
    ItsNode,
    /// Another, which is zero where the node is: the margin as
    /// `free_identity` returned it. Past the number, a zero the identity
    /// test proves settles it, and nothing else read off the node does.
    ZeroWithItsNode,
    /// Another, of which the node says nothing: computed from a margin
    /// `free_identity` returned. With `m` bounding `|h|` beside `h`,
    /// `m − h` has the zero form and is `2|h|`. The number alone is read.
    Unrelated,
}

/// **Which posed reading a [`SymOp::Reading`] node is**: its payload.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[repr(u64)]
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
    /// [`Real::axis_foot`]'s offset along the first axis, over `at`,
    /// `by`, `o`, `k` and `r` (thirteen operands).
    AxisRadialX = 6,
    /// [`Real::axis_foot`]'s offset along the second axis.
    AxisRadialY = 7,
    /// [`Real::axis_foot`]'s offset along the third axis.
    AxisRadialZ = 8,
    /// [`Real::axis_foot`]'s standing off the cylinder.
    AxisOffset = 9,
    /// [`Real::sphere_offset`] over `at`, `o` and `r` (seven operands).
    SphereOffset = 10,
    /// [`Real::direction_angle`], over `y` and `x`.
    DirectionAngle = 11,
    /// [`Real::cone_foot`]'s offset along the first axis, over `at`,
    /// `by`, `apex`, `k` and `slope` (thirteen operands).
    ConeRadialX = 14,
    /// [`Real::cone_foot`]'s offset along the second axis.
    ConeRadialY = 15,
    /// [`Real::cone_foot`]'s offset along the third axis.
    ConeRadialZ = 16,
    /// [`Real::cone_foot`]'s height from the apex.
    ConeHeight = 17,
    /// [`Real::cone_foot`]'s standing off the cone.
    ConeOffset = 18,
    /// [`Real::tube_stand`], over `at`, `o`, `k`, `rho`, `major` and
    /// `minor` (twelve operands).
    TubeStand = 19,
    /// [`Real::nearest_unit`]'s three entries over `v`: the first's
    /// payload, the others the two after it.
    NearestUnit = 20,
    /// [`Real::nearest_rotation`]'s nine entries over the columns `m`:
    /// the first's payload, the others the eight after it, column by
    /// column.
    NearestRotation = 23,
    /// [`Real::slope_sin_cos`]'s sine, over the slope.
    SlopeSin = 32,
    /// [`Real::slope_sin_cos`]'s cosine, over the slope.
    SlopeCos = 33,
    /// [`Real::unit_along`]'s three entries over `v`: the first's payload,
    /// the others the two after it.
    UnitAlong = 34,
    /// [`Real::cross_of_units`]'s three entries over `u` and `v` (six
    /// operands): the first's payload, the others the two after it.
    CrossOfUnits = 37,
    /// [`Real::meet_of_planes`]'s three entries over the normals and the sides
    /// (twelve operands): the first's payload, the others the two after it.
    MeetOfPlanes = 40,
    /// [`crate::real::sum`] over its terms, held last first ([`SymSum`]).
    Sum = 43,
}

impl Posed {
    /// Every reading, in the order of their payloads.
    const ALL: [Self; 25] = [
        Self::DifferenceDot,
        Self::HarmonicBelly,
        Self::QuarticDisc,
        Self::QuarticDepth,
        Self::SinOfATwelfth,
        Self::AxisRadialX,
        Self::AxisRadialY,
        Self::AxisRadialZ,
        Self::AxisOffset,
        Self::SphereOffset,
        Self::DirectionAngle,
        Self::ConeRadialX,
        Self::ConeRadialY,
        Self::ConeRadialZ,
        Self::ConeHeight,
        Self::ConeOffset,
        Self::TubeStand,
        Self::NearestUnit,
        Self::NearestRotation,
        Self::SlopeSin,
        Self::SlopeCos,
        Self::UnitAlong,
        Self::CrossOfUnits,
        Self::MeetOfPlanes,
        Self::Sum,
    ];

    /// The reading `payload` names, and which of its entries.
    pub(super) fn of(payload: u64) -> Option<(Self, usize)> {
        Self::ALL.into_iter().find_map(|p| {
            let entry = payload.checked_sub(p as u64)?;
            (entry < p.entries()).then_some((p, entry as usize))
        })
    }

    /// How many payloads the reading takes, one an entry.
    const fn entries(self) -> u64 {
        match self {
            Self::NearestUnit | Self::UnitAlong | Self::CrossOfUnits | Self::MeetOfPlanes => 3,
            Self::NearestRotation => 9,
            Self::DifferenceDot
            | Self::HarmonicBelly
            | Self::QuarticDisc
            | Self::QuarticDepth
            | Self::SinOfATwelfth
            | Self::AxisRadialX
            | Self::AxisRadialY
            | Self::AxisRadialZ
            | Self::AxisOffset
            | Self::SphereOffset
            | Self::DirectionAngle
            | Self::ConeRadialX
            | Self::ConeRadialY
            | Self::ConeRadialZ
            | Self::ConeHeight
            | Self::ConeOffset
            | Self::TubeStand
            | Self::SlopeSin
            | Self::SlopeCos
            | Self::Sum => 1,
        }
    }
}

/// No two readings share a payload: each one's range ends before the next
/// one's first.
const _: () = {
    let mut k = 1;
    while k < Posed::ALL.len() {
        let before = Posed::ALL[k - 1];
        assert!(before as u64 + before.entries() <= Posed::ALL[k] as u64);
        k += 1;
    }
};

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
/// from outside (a parameter, an opaque value, a place, the free
/// variable), for a hull, whose number is a function of its operands'
/// enclosures and not of their reals ([`Sym::hull`]), and for a group,
/// which is no number.
pub(super) fn number<T: Real>(op: SymOp, payload: u64, x: &[T]) -> Option<T> {
    Some(match op {
        SymOp::Param
        | SymOp::Opaque
        | SymOp::Numbered(_)
        | SymOp::Free
        | SymOp::Hull
        | SymOp::Group => {
            return None;
        }
        // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — none of the four: a Lit
        //   node's own f64, the constant the node stands for, entered at T by the one valuation
        //   (EX2), which numbers the build (Sym's from_f64, through Sym::literal) and the point
        //   reading alike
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
            (Posed::DifferenceDot, _) => {
                let (q, o, n) = dot_of(x);
                T::difference_dot(q, o, n)
            }
            (Posed::HarmonicBelly, _) => {
                let (curve, o, n) = belly_of(x);
                T::harmonic_belly(curve, o, n)
            }
            (Posed::QuarticDisc, _) => pair(Pair::Quartic, x)[0],
            (Posed::QuarticDepth, _) => pair(Pair::Quartic, x)[1],
            (Posed::SinOfATwelfth, _) => T::sin_of_a_twelfth(),
            (Posed::NearestUnit, r) => T::nearest_unit([x[0], x[1], x[2]])[r],
            (Posed::UnitAlong, r) => T::unit_along([x[0], x[1], x[2]])[r],
            (Posed::CrossOfUnits, r) => {
                T::cross_of_units([x[0], x[1], x[2]], [x[3], x[4], x[5]])[r]
            }
            (Posed::MeetOfPlanes, r) => {
                let (a, b, c) = dot_of(x);
                T::meet_of_planes([a, b, c], [x[9], x[10], x[11]])[r]
            }
            (Posed::NearestRotation, i) => {
                let (a, b, c) = dot_of(x);
                T::nearest_rotation([a, b, c])[i / 3][i % 3]
            }
            (Posed::AxisRadialX, _) => foot(x).radial[0],
            (Posed::AxisRadialY, _) => foot(x).radial[1],
            (Posed::AxisRadialZ, _) => foot(x).radial[2],
            (Posed::AxisOffset, _) => foot(x).offset,
            (Posed::SphereOffset, _) => {
                T::sphere_offset([x[0], x[1], x[2]], [x[3], x[4], x[5]], x[6])
            }
            (Posed::DirectionAngle, _) => x[0].direction_angle(x[1]),
            (Posed::ConeRadialX, _) => cone_foot(x).radial[0],
            (Posed::ConeRadialY, _) => cone_foot(x).radial[1],
            (Posed::ConeRadialZ, _) => cone_foot(x).radial[2],
            (Posed::ConeHeight, _) => cone_foot(x).height,
            (Posed::ConeOffset, _) => cone_foot(x).offset,
            (Posed::TubeStand, _) => {
                let (at, o, k) = dot_of(x);
                T::tube_stand(x[9], at, o, k, x[10], x[11])
            }
            (Posed::SlopeSin, _) => x[0].slope_sin_cos().0,
            (Posed::SlopeCos, _) => x[0].slope_sin_cos().1,
            (Posed::Sum, _) => {
                let terms: Vec<T> = x.iter().rev().copied().collect();
                crate::real::sum(&terms)
            }
        },
    })
}

/// **The operand layout of the posed readings**, spelled once: each
/// `*_operands` flattens a reading's arguments into its group's order,
/// and the `*_of` beside it is what [`number`] reads them back with.
fn dot_operands<X: Copy>(q: [X; 3], o: [X; 3], n: [X; 3]) -> [X; 9] {
    [q[0], q[1], q[2], o[0], o[1], o[2], n[0], n[1], n[2]]
}

fn dot_of<X: Copy>(x: &[X]) -> ([X; 3], [X; 3], [X; 3]) {
    let v = |i: usize| [x[i], x[i + 1], x[i + 2]];
    (v(0), v(3), v(6))
}

fn foot_operands<X: Copy>(at: [X; 3], by: [X; 3], o: [X; 3], k: [X; 3], r: X) -> [X; 13] {
    [
        at[0], at[1], at[2], by[0], by[1], by[2], o[0], o[1], o[2], k[0], k[1], k[2], r,
    ]
}

fn foot<T: Real>(x: &[T]) -> crate::AxisFoot<T> {
    let v = |i: usize| [x[i], x[i + 1], x[i + 2]];
    T::axis_foot(v(0), v(3), v(6), v(9), x[12])
}

fn cone_foot<T: Real>(x: &[T]) -> crate::ConeFoot<T> {
    let v = |i: usize| [x[i], x[i + 1], x[i + 2]];
    T::cone_foot(v(0), v(3), v(6), v(9), x[12])
}

fn belly_operands<X: Copy>(curve: StoredHarmonic<X>, o: [X; 3], n: [X; 3]) -> [X; 19] {
    let StoredHarmonic {
        at: a,
        axis: w,
        u_ref: u,
        semi,
        phase,
    } = curve;
    [
        a[0], a[1], a[2], w[0], w[1], w[2], u[0], u[1], u[2], semi.0, semi.1, phase.0, phase.1,
        o[0], o[1], o[2], n[0], n[1], n[2],
    ]
}

fn belly_of<X: Copy>(x: &[X]) -> (StoredHarmonic<X>, [X; 3], [X; 3]) {
    let v = |i: usize| [x[i], x[i + 1], x[i + 2]];
    let curve = StoredHarmonic {
        at: v(0),
        axis: v(3),
        u_ref: v(6),
        semi: (x[9], x[10]),
        phase: (x[11], x[12]),
    };
    (curve, v(13), v(16))
}

/// **How many operands a group entry holds in its own slots** when
/// `left` remain: all of them up to three, else two, its third slot
/// linking the entry that holds the rest. [`group`] writes and
/// [`operands`] reads by it.
fn held(left: usize) -> usize {
    if left <= 3 { left } else { 2 }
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
        let here = held(left);
        out.extend_from_slice(&g.kids[..here]);
        if here == left {
            break;
        }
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

/// The group entry holding `ids` ([`held`]); its payload is how many it
/// holds in all.
fn group(ids: &[SymId]) -> SymId {
    if ids.is_empty() {
        return SymId::UNRECORDED;
    }
    let mut kids = [SymId::UNRECORDED; 3];
    let here = held(ids.len());
    kids[..here].copy_from_slice(&ids[..here]);
    if here < ids.len() {
        kids[2] = group(&ids[here..]);
    }
    intern(SymNode {
        op: SymOp::Group,
        payload: ids.len() as u64,
        kids,
    })
}

/// **`Sym`'s running sum**: the plain sum's expression, and `T`'s sum for
/// the number. Read past two terms it is a reading ([`Posed::Sum`]) whose
/// group holds the terms last first, so that the sum one term longer links
/// the entries it shares, and neither makes nor walks them again.
#[derive(Clone, Copy, Debug)]
pub struct SymSum<T: Real> {
    plain: Sym<T>,
    number: T::Sum,
    terms: u64,
    /// The last term and the one before it.
    last: [SymId; 2],
    /// The group of every term, and the group of all but the last: an
    /// entry holds two terms ([`held`]), so the next sum links the second.
    /// Unrecorded for one term, whose group nothing links.
    groups: [SymId; 2],
}

impl<T: Real> crate::real::RunningSum<Sym<T>> for SymSum<T> {
    fn of(first: Sym<T>) -> Self {
        Self {
            plain: first,
            number: T::Sum::of(first.value),
            terms: 1,
            last: [first.node, SymId::UNRECORDED],
            groups: [SymId::UNRECORDED; 2],
        }
    }

    fn and(self, term: Sym<T>) -> Self {
        let terms = self.terms + 1;
        let ([last, before], [all, but_last]) = (self.last, self.groups);
        let here = match terms {
            2 => group(&[term.node, last]),
            3 => group(&[term.node, last, before]),
            _ => intern(SymNode {
                op: SymOp::Group,
                payload: terms,
                kids: [term.node, last, but_last],
            }),
        };
        Self {
            plain: self.plain + term,
            number: self.number.and(term.value),
            terms,
            last: [term.node, last],
            groups: [here, all],
        }
    }

    fn read(self) -> Sym<T> {
        if self.terms <= 2 {
            return self.plain;
        }
        // What the number rests on is the plain sum's, over the same terms.
        Sym {
            value: self.number.read(),
            node: intern(SymNode {
                op: SymOp::Reading,
                payload: Posed::Sum as u64,
                kids: [self.plain.node, self.groups[0], SymId::UNRECORDED],
            }),
            ..self.plain
        }
    }
}

impl<T: Copy> Sym<T> {
    /// The number: this value's node evaluated at `T`, or the bound a
    /// [`crate::Decide::free_identity`] margin carries beside its identity.
    #[must_use]
    pub fn value(self) -> T {
        self.value
    }

    /// **The number, for the symbolic module's own arithmetic**: every
    /// operation makes its number from its operands' ([`number`]), and
    /// every trait the scalar implements (`Real`, `Bounds`, `SpanLocate`,
    /// `Decide`) reads it, so `sym` reads it everywhere. Which real it is
    /// a reading of is [`NumberOf`]'s to say. It is
    /// [`Sym::value`] under a module-private name because the lint that
    /// holds `Sym::value` outside the module (`clippy.toml`, a class and a
    /// reason at each use) would otherwise stand on every line of the
    /// scalar's own arithmetic. What that leaves unguarded inside `sym` is
    /// a sign taken from the number by hand; the read door's gate
    /// (`scripts/gates/read-door.sh`) states it as its blind spot, and
    /// holds every `sign_within` in the module to a class marked at its
    /// site.
    pub(super) fn own_number(self) -> T {
        self.value
    }
}

impl<T> Sym<T> {
    /// This value's DAG node.
    #[must_use]
    pub fn node(self) -> SymId {
        self.node
    }

    /// **The Zeros this value's form was chosen on** ([`Rests`]): its own
    /// marks and those of every value it was computed from.
    #[must_use]
    pub fn rests(self) -> Rests {
        self.rests
    }

    /// **Whether the number bounds another real than the node's**
    /// ([`NumberOf`]), so that no enclosure of the node is met with it,
    /// checked against it or compared to it.
    pub(super) fn bounds_another_real(self) -> bool {
        self.number_of != NumberOf::ItsNode
    }

    /// **Whether the node's vanishing proves the number's real zero**
    /// ([`NumberOf`]).
    pub(super) fn zero_with_its_node(self) -> bool {
        self.number_of != NumberOf::Unrelated
    }

    /// **A place** ([`crate::Real::from_place`]): `value` is the place
    /// `x` at the lane scalar, and the node carries `x` and a name of its
    /// own, minted as [`Self::opaque`] mints one, so two places are two
    /// unknowns to the normal form whatever their numbers.
    #[must_use]
    pub(super) fn place(value: T, x: f64) -> Self {
        let (scope, ordinal) = mint::take();
        let node = SymNode::numbered(super::Numbered::Place, scope, ordinal, x);
        #[cfg(feature = "sym-profile-testing")]
        super::profile::record_place(node.numbered_indet());
        Self {
            value,
            node: intern(node),
            rests: Rests::NONE,
            number_of: NumberOf::ItsNode,
        }
    }

    /// **A margin's bound** ([`crate::Real::from_bound`]): `value` is the
    /// bound `x` at the lane scalar, named as [`Self::place`] names a
    /// place, so two bounds are two unknowns whatever their numbers.
    #[must_use]
    pub(super) fn bound(value: T, x: f64) -> Self {
        let (scope, ordinal) = mint::take();
        Self {
            value,
            node: intern(SymNode::numbered(super::Numbered::Bound, scope, ordinal, x)),
            rests: Rests::NONE,
            number_of: NumberOf::ItsNode,
        }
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
            rests: Rests::NONE,
            number_of: NumberOf::ItsNode,
        }
    }

    /// A value bound as the document PARAMETER `symbol` — the one door
    /// that introduces an indeterminate. No bracket is recorded, so the
    /// decision read ([`super::signed`]) can certify no decision over
    /// this parameter; a caller holding the box's bounds uses
    /// [`Self::param_over`].
    #[must_use]
    pub fn param(symbol: super::ParamSymbol, value: T) -> Self {
        // A value minted with no bracket encloses its real at `value`:
        // a bracket recorded for `symbol` later is a move (`sym::read`).
        super::SESSION.with(|s| {
            if let Some(sess) = s.borrow_mut().as_mut() {
                let p = super::indet_param(symbol.0);
                if !sess.params.contains_key(&p) {
                    sess.reads.minted_bare(p);
                }
            }
        });
        Self {
            value,
            node: intern(SymNode {
                op: SymOp::Param,
                payload: symbol.0,
                kids: [SymId::UNRECORDED; 3],
            }),
            rests: Rests::NONE,
            number_of: NumberOf::ItsNode,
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
            rests: Rests::NONE,
            number_of: NumberOf::ItsNode,
        }
    }
}

impl<T: Real> Sym<T> {
    /// **Named exception: the change-of-scalar lift to the value part**
    /// ([`Real::without_tangent`]): the same node, its number `T`'s read
    /// down to [`Real::Value`].
    pub(super) fn tangentless(self) -> Sym<T::Value> {
        Sym {
            value: self.value.without_tangent(),
            node: self.node,
            rests: self.rests,
            number_of: self.number_of,
        }
    }

    /// [`NumberOf`] a value computed from `operands`.
    fn computed_from(operands: &[Self]) -> NumberOf {
        if operands.iter().any(|x| x.bounds_another_real()) {
            NumberOf::Unrelated
        } else {
            NumberOf::ItsNode
        }
    }

    /// Interns `node`, numbered `value`, resting on what `operands` rest
    /// on. Private: every caller hands it a number [`number`] or `pair`
    /// made for that node, but [`Sym::hull`], which hands it the hull's.
    fn minted(node: SymNode, value: T, operands: &[Self]) -> Self {
        Self {
            value,
            node: intern(node),
            rests: operands.iter().fold(Rests::NONE, |all, x| all.and(x.rests)),
            number_of: Self::computed_from(operands),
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
        Self::minted(SymNode { op, payload, kids }, value, &operands)
    }

    /// The literal `x` ([`SymNode::literal`]), numbered `T::from_f64(x)`.
    pub(super) fn literal(x: f64) -> Self {
        let Some(value) = number(SymOp::Lit, x.to_bits(), &[]) else {
            unreachable!("a literal is numbered")
        };
        Self::minted(SymNode::literal(x), value, &[])
    }

    /// [`Real::difference_dot`]: a reading over the plain formula.
    pub(super) fn posed_difference_dot(q: [Self; 3], o: [Self; 3], n: [Self; 3]) -> Self {
        let plain = crate::real::plain_difference_dot(q, o, n);
        Self::reading(Posed::DifferenceDot, plain, &dot_operands(q, o, n))
    }

    /// [`Real::harmonic_belly`]: a reading over the plain formula.
    pub(super) fn posed_harmonic_belly(
        curve: StoredHarmonic<Self>,
        o: [Self; 3],
        n: [Self; 3],
    ) -> Self {
        let plain = crate::real::plain_harmonic_belly(curve, o, n);
        Self::reading(Posed::HarmonicBelly, plain, &belly_operands(curve, o, n))
    }

    /// [`Real::direction_angle`]: a reading over the angle of the unit
    /// direction, `atan2(y/ρ, x/ρ)`.
    pub(super) fn posed_direction_angle(y: Self, x: Self) -> Self {
        let rho = (x.powi(2) + y.powi(2)).sqrt();
        let plain = (y / rho).atan2(x / rho);
        Self::reading(Posed::DirectionAngle, plain, &[y, x])
    }

    /// [`Real::sin_of_a_twelfth`]: a reading over the `Sin` node of
    /// `τ/12`, numbered `T`'s `1/2`; the tier folds a constant angle
    /// itself (`trig_at_rational_pi`, rule H's settle).
    pub(super) fn posed_sin_of_a_twelfth() -> Self {
        let angle = Self::tau() / Self::from_f64(12.0);
        Self::reading(Posed::SinOfATwelfth, Self::of(SymOp::Sin, 0, [angle]), &[])
    }

    /// [`Real::quartic_sign_algebra`]'s `Δ` and `D`: readings over the
    /// plain formulas, both numbered by one call.
    pub(super) fn posed_quartic(p: Self, q_hat: Self, s: Self) -> [Self; 2] {
        let plain = crate::real::plain_quartic_sign_algebra(p, q_hat, s);
        let operands = [p, q_hat, s];
        let [disc, depth] = pair(Pair::Quartic, &operands.map(|x| x.value));
        [
            Self::minted(
                Self::reading_node(Posed::QuarticDisc as u64, plain[0], &operands),
                disc,
                &operands,
            ),
            Self::minted(
                Self::reading_node(Posed::QuarticDepth as u64, plain[1], &operands),
                depth,
                &operands,
            ),
        ]
    }

    /// [`Real::nearest_rotation`]: nine readings over the entries of `m`
    /// themselves, all numbered by one call.
    pub(super) fn posed_nearest_rotation(m: [[Self; 3]; 3]) -> [[Self; 3]; 3] {
        let value = T::nearest_rotation(m.map(|c| c.map(|x| x.value)));
        let operands = dot_operands(m[0], m[1], m[2]);
        core::array::from_fn(|c| {
            core::array::from_fn(|r| {
                let payload = Posed::NearestRotation as u64 + (3 * c + r) as u64;
                Self::minted(
                    Self::reading_node(payload, m[c][r], &operands),
                    value[c][r],
                    &operands,
                )
            })
        })
    }

    /// [`Real::nearest_unit`]: three readings over the entries of `v`
    /// themselves, all numbered by one call.
    pub(super) fn posed_nearest_unit(v: [Self; 3]) -> [Self; 3] {
        let value = T::nearest_unit(v.map(|x| x.value));
        core::array::from_fn(|r| {
            let payload = Posed::NearestUnit as u64 + r as u64;
            Self::minted(Self::reading_node(payload, v[r], &v), value[r], &v)
        })
    }

    /// [`Real::unit_along`]: three readings over the plain quotient's
    /// entries, all numbered by one call.
    pub(super) fn posed_unit_along(v: [Self; 3]) -> [Self; 3] {
        let plain = crate::real::plain_unit_along(v);
        let value = T::unit_along(v.map(|x| x.value));
        core::array::from_fn(|r| {
            let payload = Posed::UnitAlong as u64 + r as u64;
            Self::minted(Self::reading_node(payload, plain[r], &v), value[r], &v)
        })
    }

    /// [`Real::cross_of_units`]: three readings over the plain cross's
    /// components, so an expression in them is no longer than it was.
    pub(super) fn posed_cross_of_units(u: [Self; 3], v: [Self; 3]) -> [Self; 3] {
        let plain = crate::real::plain_cross(u, v);
        let value = T::cross_of_units(u.map(|x| x.value), v.map(|x| x.value));
        let operands = [u[0], u[1], u[2], v[0], v[1], v[2]];
        core::array::from_fn(|r| {
            let payload = Posed::CrossOfUnits as u64 + r as u64;
            Self::minted(
                Self::reading_node(payload, plain[r], &operands),
                value[r],
                &operands,
            )
        })
    }

    /// [`Real::meet_of_planes`]: three readings over Cramer's rule, all
    /// numbered by one call.
    pub(super) fn posed_meet_of_planes(normals: [[Self; 3]; 3], sides: [Self; 3]) -> [Self; 3] {
        let plain = crate::real::plain_meet_of_planes(normals, sides);
        let value = T::meet_of_planes(normals.map(|n| n.map(|x| x.value)), sides.map(|x| x.value));
        let [a, b, c] = normals;
        let [d, e, f] = sides;
        let operands = [
            a[0], a[1], a[2], b[0], b[1], b[2], c[0], c[1], c[2], d, e, f,
        ];
        core::array::from_fn(|r| {
            let payload = Posed::MeetOfPlanes as u64 + r as u64;
            Self::minted(
                Self::reading_node(payload, plain[r], &operands),
                value[r],
                &operands,
            )
        })
    }

    /// [`Real::axis_foot`]: four readings over the plain formulas, all
    /// numbered by one call.
    pub(super) fn posed_axis_foot(
        at: [Self; 3],
        by: [Self; 3],
        o: [Self; 3],
        k: [Self; 3],
        r: Self,
    ) -> crate::AxisFoot<Self> {
        let plain = crate::real::plain_axis_foot(at, by, o, k, r);
        let operands = foot_operands(at, by, o, k, r);
        let values = foot(&operands.map(|x| x.value));
        let read = |posed: Posed, plain: Self, value: T| {
            Self::minted(
                Self::reading_node(posed as u64, plain, &operands),
                value,
                &operands,
            )
        };
        crate::AxisFoot {
            radial: [
                read(Posed::AxisRadialX, plain.radial[0], values.radial[0]),
                read(Posed::AxisRadialY, plain.radial[1], values.radial[1]),
                read(Posed::AxisRadialZ, plain.radial[2], values.radial[2]),
            ],
            offset: read(Posed::AxisOffset, plain.offset, values.offset),
        }
    }

    /// [`Real::cone_foot`]: five readings over the plain formulas, all
    /// numbered by one call.
    pub(super) fn posed_cone_foot(
        at: [Self; 3],
        by: [Self; 3],
        apex: [Self; 3],
        k: [Self; 3],
        slope: Self,
    ) -> crate::ConeFoot<Self> {
        let plain = crate::real::plain_cone_foot(at, by, apex, k, slope);
        let operands = foot_operands(at, by, apex, k, slope);
        let values = cone_foot(&operands.map(|x| x.value));
        let read = |posed: Posed, plain: Self, value: T| {
            Self::minted(
                Self::reading_node(posed as u64, plain, &operands),
                value,
                &operands,
            )
        };
        crate::ConeFoot {
            radial: [
                read(Posed::ConeRadialX, plain.radial[0], values.radial[0]),
                read(Posed::ConeRadialY, plain.radial[1], values.radial[1]),
                read(Posed::ConeRadialZ, plain.radial[2], values.radial[2]),
            ],
            height: read(Posed::ConeHeight, plain.height, values.height),
            offset: read(Posed::ConeOffset, plain.offset, values.offset),
        }
    }

    /// [`Real::slope_sin_cos`]: two readings over the plain formulas,
    /// both numbered by one call.
    pub(super) fn posed_slope_sin_cos(self) -> (Self, Self) {
        let plain = crate::real::plain_slope_sin_cos(self);
        let values = self.value.slope_sin_cos();
        let read = |posed: Posed, plain: Self, value: T| {
            Self::minted(
                Self::reading_node(posed as u64, plain, &[self]),
                value,
                &[self],
            )
        };
        (
            read(Posed::SlopeSin, plain.0, values.0),
            read(Posed::SlopeCos, plain.1, values.1),
        )
    }

    /// [`Real::sphere_offset`], a posed reading.
    pub(super) fn posed_sphere_offset(at: [Self; 3], o: [Self; 3], r: Self) -> Self {
        let plain = crate::real::plain_sphere_offset(at, o, r);
        Self::reading(
            Posed::SphereOffset,
            plain,
            &[at[0], at[1], at[2], o[0], o[1], o[2], r],
        )
    }

    /// [`Real::tube_stand`]: a reading over the plain formula.
    pub(super) fn posed_tube_stand(
        rho: Self,
        at: [Self; 3],
        o: [Self; 3],
        k: [Self; 3],
        major: Self,
        minor: Self,
    ) -> Self {
        let plain = crate::real::plain_tube_stand(rho, at, o, k, major, minor);
        let [a, b, c, d, e, f, g, h, i] = dot_operands(at, o, k);
        let operands = [a, b, c, d, e, f, g, h, i, rho, major, minor];
        Self::reading(Posed::TubeStand, plain, &operands)
    }

    /// **A posed reading**: the node of `posed` over the plain formula's
    /// `plain`, numbered by [`number`] over `operands`.
    fn reading(posed: Posed, plain: Self, operands: &[Self]) -> Self {
        let values: Vec<T> = operands.iter().map(|x| x.value).collect();
        let Some(value) = number(SymOp::Reading, posed as u64, &values) else {
            unreachable!("every posed reading is numbered")
        };
        Self::minted(
            Self::reading_node(posed as u64, plain, operands),
            value,
            operands,
        )
    }

    fn reading_node(payload: u64, plain: Self, operands: &[Self]) -> SymNode {
        let ids: Vec<SymId> = operands.iter().map(|x| x.node).collect();
        SymNode {
            op: SymOp::Reading,
            payload,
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
            Self::minted(node(SymOp::Sin), s, &[self]),
            Self::minted(node(SymOp::Cos), c, &[self]),
        )
    }

    /// **Named exception: the meet of two readings** ([`Real::meet_readings`]).
    /// The number is `T`'s meet of `first`'s and `second`'s, the node
    /// `first`'s: at `Sym<Interval>` the intersection, a tighter
    /// enclosure of `first`'s real than its node's evaluation and still
    /// an enclosure of it; at `Sym<f64>` `first`'s number alone. A node of
    /// its own would differ between the `f64` and `Interval` runs, so
    /// the meet is not an entry of [`number`]. `second` is built only
    /// where `T` meets, and must mint nothing there, or names would
    /// differ between the two scalars: a debug assertion holds it. Where
    /// it is built the number is narrowed by it, so the meet rests on
    /// what either reading does.
    pub(super) fn meeting(first: Self, second: impl FnOnce() -> Self) -> Self {
        let (mut rests, mut number_of) = (first.rests, first.number_of);
        let value = T::meet_readings(first.value, || {
            let before = mint::place();
            let second = second();
            debug_assert!(
                mint::place() == before,
                "meet_readings: the second reading minted a name"
            );
            rests = rests.and(second.rests);
            number_of = Self::computed_from(&[first, second]);
            second.value
        });
        Self {
            value,
            node: first.node,
            rests,
            number_of,
        }
    }

    /// **Named exception: a limb identity** ([`crate::Decide::free_identity`]).
    /// The number is `self`'s, the node the identity's, built over a
    /// free variable ([`SymOp::Free`]) minted at the value the caller
    /// reads the carrier at; the identity's own number is discarded,
    /// because the margin's reading is the caller's and not the
    /// identity's evaluation over the box ([`NumberOf`])
    /// (`work/decide/register-equal-and-free-identity-are-answered-by-every-scalar.md`).
    fn identity_over_free(self, identity: impl FnOnce(&dyn Fn(Self) -> Self) -> Self) -> Self {
        let free = |at: Self| Self::free(at.value);
        let identity = identity(&free);
        Self {
            value: self.value,
            node: identity.node,
            rests: self.rests.and(identity.rests),
            number_of: if identity.bounds_another_real() {
                NumberOf::Unrelated
            } else {
                NumberOf::ZeroWithItsNode
            },
        }
    }
}

impl<T: Decide> Sym<T> {
    /// The decision, kept by the re-valuation recorder where one is
    /// installed.
    fn decide_noted(self, asks: super::Asks, against: Against) -> Result<SettledSign, OpenSign> {
        #[cfg(feature = "sym-revalue-testing")]
        let noted = super::revalue::note(self, asks);
        let decided = self.decide_sign(asks, against);
        #[cfg(feature = "sym-revalue-testing")]
        super::revalue::settle(noted, &decided);
        decided
    }
}

/// **The whole of the tier's effect on decision-making** (E12): the
/// symbolic step happens INSIDE the scalar, so `k_stats::decide`, its
/// private `classify` and every funnel site are untouched by
/// construction.
///
/// The two clauses of the theorem, in order:
///
/// 1. **the computation was defined on the whole input box**, checked
///    in TWO places because one scalar cannot see both halves of it.
///
///    *The value side.* [`MarginKind::Invalid`](crate::MarginKind::Invalid) is the arm every scalar
///    returns for a domain violation it can see —
///    [`crate::Interval::sign_within`] for an uncertified enclosure,
///    `f64` and [`crate::Probe`] for NaN — so the numeric channel
///    already answers that question and this impl needs no bracket door
///    of its own. Without it, `sqrt(-1) − sqrt(-1)` decides `Zero` on an
///    expression with no real value.
///
///    *The form side*, and it is not decoration:
///    **[`Form::poisoned`](super::Form::poisoned)**. At `f64` and `Probe` the only thing
///    `Invalid` catches is NaN, and a violation can hide behind a
///    perfectly finite value — `atan(1/(x−x)) − atan(1/(x−x))` is
///    `atan(+inf) − atan(+inf)` = `π/2 − π/2` = a finite `0.0`, with no
///    real behind it anywhere. So a form built through a division by the
///    ZERO polynomial is poisoned, the poison propagates through every
///    combinator, and a poisoned form is never zero. That is the half
///    the value channel structurally cannot supply at a point scalar.
///
///    (At `Interval` the same expression violates the domain visibly —
///    the division is empty and the decoration drops — so the value side
///    catches it there. Both halves are present at every base scalar
///    because neither one is sufficient at all of them.)
/// 2. **the node's normal form is the zero polynomial**, computed with
///    exact rational coefficients from the parameter symbols down.
///    Nothing in that computation reads a value.
///
/// Together they say: the margin is a real number, and that real number
/// is zero at every parameter point of the box. `Sign::Zero` is then a
/// theorem, not a measurement — which is why no band is consulted and
/// why the answer does not depend on the box's width.
///
/// **The numeric channel runs FIRST, always**, which costs one
/// `sign_within` on the symbolic path and buys two things: clause 1 above
/// and an honest K sample. At `Probe` the base scalar records the margin
/// it classified before this impl overrides the answer, so the funnel's
/// sample carries a real number and is merely RE-TAGGED
/// ([`crate::k_stats`]'s `retag_at`) rather than replaced
/// by one with no margin in it — at the index taken BEFORE the base
/// scalar ran, so the row re-tagged is this decision's own.
///
/// **And a definite non-zero numeric answer is the answer.** A
/// certified enclosure that excludes zero is a proof that the margin is
/// not zero, and at a point scalar the rounded reading is what the
/// construction compares; either way nothing the tier could say would
/// change the sign returned, so the tier is asked nothing there: no
/// form, no registry walk, no count. Whether the algebra or a
/// registration WOULD have claimed `Zero` on a margin the numbers
/// decided is a question about the kernel, asked by the test
/// instrument (`sym::contradiction`, test-only) and by no shipped build (ERROR-DESIGN
/// E12, "the two channels are checked where an answer is returned").
///
/// **Where the tier answers `Zero` at an EXACT witness, the certified
/// enclosure contains 0** — asserted in debug builds, at every rung, a
/// retry's and the registry door's included ([`Witness`](crate::Witness);
/// the assertion's site argues it).
///
/// **Where the value reads no definite sign at an exact witness, the
/// margin is read at one point of the box before the tier is asked**
/// ([`point`](super::point)): an enclosure there that excludes 0 proves it no identity
/// over the box, and the identity test is asked nothing. The read door
/// below still reads such a margin over a box, its forms included
/// (a non-identity, whose sign is to be had); where it is shut or
/// leaves the margin unsettled, the numeric reading is the answer
/// (ERROR-DESIGN E12). A reading that holds 0, or declines, leaves the
/// ask as it was.
///
/// **Where the value leaves the margin undecided or reads it invalid,
/// over a box, the read door reads it** ([`read`](super::read); its lane's
/// side is [`LaneBox`](super::LaneBox)): on the value's enclosure met
/// with its expression's, after the identity test and never in place of
/// a definite sign or an in-band `Zero` of the value.
///
/// **A bound over a stretch is asked less**: its number, then its
/// expression's first-order enclosure, and no proof
/// ([`Decide::hull_bound_within`]). **So is a pick off the record**: its
/// number, then the whole read door, and no proof
/// ([`Asks::Pick`](super::Asks::Pick)).
///
/// **A margin whose number bounds another real than its node's**
/// ([`NumberOf`]) is read by its number, and past that by the identity
/// test alone, and only as [`Decide::free_identity`] returned it: a value
/// computed from one is read by its number and nothing more.
///
/// Everything else is `T::sign_within` verbatim.
impl<T: Decide> Decide for Sym<T> {
    /// The upper end of the value's expression over the box, by the read
    /// door (E12); the number's own where the value does not move or the
    /// door gives none.
    fn reach_over(self) -> crate::solved::Reach {
        self.read_as(Decide::reach_over, Decide::reach_over)
    }

    fn sign_within(self, against: impl Into<Against>) -> Result<SettledSign, OpenSign> {
        let against = against.into();
        let asks = if against.asks_a_pick() {
            super::Asks::Pick
        } else if against.keeps_the_proof() {
            super::Asks::KeptProof
        } else {
            super::Asks::Value
        };
        self.decide_noted(asks, against)
    }

    fn hull_bound_within(self, against: impl Into<Against>) -> Result<SettledSign, OpenSign> {
        self.decide_noted(super::Asks::HullBound, against.into())
    }

    fn zero_as_read_within(self, against: impl Into<Against>) -> Result<SettledSign, OpenSign> {
        self.decide_noted(super::Asks::ZeroAsRead, against.into())
    }

    fn undecided_between(ends: (f64, f64), against: Against) -> OpenSign {
        let undecided = T::undecided_between(ends, against);
        super::note_undecided_between(ends, T::WITNESS, undecided)
    }

    /// The named exception [`Sym::identity_over_free`], the limb identity.
    fn free_identity<F>(self, identity: F) -> Self
    where
        F: FnOnce(&dyn Fn(Self) -> Self) -> Self,
    {
        self.identity_over_free(identity)
    }

    /// The same value, marked ([`Rests`]).
    fn resting_on(self, zero: MarginDiag) -> Self {
        Self {
            rests: self.rests.and(Rests::on(zero)),
            ..self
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
            &[self, other],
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

    /// Two small steps taken far out, and the way back.
    pub(in crate::sym) fn sum<T: Real>(x: T, y: T) -> T {
        crate::real::sum(&out_and_back(x, y))
    }

    pub(in crate::sym) fn plain_sum<T: Real>(x: T, y: T) -> T {
        let [a, b, c, d] = out_and_back(x, y);
        a + b + c + d
    }

    fn out_and_back<T: Real>(x: T, y: T) -> [T; 4] {
        [c(600.807), x, y, c(-600.763)]
    }

    fn far<T: Real>(x: T, y: T) -> ([T; 3], [T; 3], [T; 3]) {
        (
            [c::<T>(3e7) + x, c::<T>(-4e7) + y, c(0.25)],
            [c(3e7), c(-4e7), c(0.5)],
            [c::<T>(0.6) * y, c::<T>(0.8) * y, x],
        )
    }

    /// A far-centred arc grazing a plane, its phase off zero and its two
    /// halves unequal, so the phase's operands are told apart.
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
            phase: (c::<T>(1e-7) * x, c::<T>(2e-7) * y),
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

    /// The columns `(x, y, 0)`, `(−y, x, 0)`, `(0, 0, 1)`: off a rotation
    /// by `x² + y² − 1`, so each reading parts from its plain entry.
    fn turn<T: Real>(x: T, y: T) -> [[T; 3]; 3] {
        [[x, y, c(0.0)], [-y, x, c(0.0)], [c(0.0), c(0.0), c(1.0)]]
    }

    /// One digit-telling sum of a frame's entries, each weighted apart.
    fn told<T: Real>(m: [[T; 3]; 3]) -> T {
        m.into_iter()
            .flatten()
            .zip(1..)
            .fold(T::zero(), |sum, (e, k)| sum + e * c(f64::from(k * k)))
    }

    pub(in crate::sym) fn read_rotation<T: Real>(x: T, y: T) -> T {
        told(T::nearest_rotation(turn(x, y)))
    }

    pub(in crate::sym) fn plain_rotation<T: Real>(x: T, y: T) -> T {
        told(turn(x, y))
    }

    pub(in crate::sym) fn read_unit<T: Real>(x: T, y: T) -> T {
        let [a, b, d] = T::nearest_unit([x, y, x * y]);
        a + b * c(4.0) + d * c(9.0)
    }

    pub(in crate::sym) fn plain_unit<T: Real>(x: T, y: T) -> T {
        x + y * c(4.0) + x * y * c(9.0)
    }

    /// A vector of any length for the read of a direction.
    fn long<T: Real>(x: T, y: T) -> [T; 3] {
        [x + c(2.0), y, x * y]
    }

    pub(in crate::sym) fn read_unit_along<T: Real>(x: T, y: T) -> T {
        let [a, b, d] = T::unit_along(long(x, y));
        a + b * c(4.0) + d * c(9.0)
    }

    /// Two unit vectors for the read of their cross.
    fn units<T: Real>(x: T, y: T) -> [[T; 3]; 2] {
        [long(x, y), long(y, x)].map(T::unit_along)
    }

    pub(in crate::sym) fn read_cross_of_units<T: Real>(x: T, y: T) -> T {
        let [u, v] = units(x, y);
        let [a, b, d] = T::cross_of_units(u, v);
        a + b * c(4.0) + d * c(9.0)
    }

    pub(in crate::sym) fn plain_cross_of_units<T: Real>(x: T, y: T) -> T {
        let [u, v] = units(x, y);
        let [a, b, d] = crate::real::plain_cross(u, v);
        a + b * c(4.0) + d * c(9.0)
    }

    /// Three planes square to nothing, and how far each is off.
    fn planes<T: Real>(x: T, y: T) -> ([[T; 3]; 3], [T; 3]) {
        let normals = [long(x, y), long(y, x), [y, T::zero() - x, c(3.0)]].map(T::unit_along);
        (normals, [x, c(0.5), y])
    }

    pub(in crate::sym) fn read_meet_of_planes<T: Real>(x: T, y: T) -> T {
        let (normals, sides) = planes(x, y);
        let [a, b, d] = T::meet_of_planes(normals, sides);
        a + b * c(4.0) + d * c(9.0)
    }

    pub(in crate::sym) fn plain_meet_of_planes<T: Real>(x: T, y: T) -> T {
        let (normals, sides) = planes(x, y);
        let [a, b, d] = crate::real::plain_meet_of_planes(normals, sides);
        a + b * c(4.0) + d * c(9.0)
    }

    /// `τ`, which a `Sym` spells `2·π`: exact, so no reading.
    pub(in crate::sym) fn tau<T: Real>(x: T, _: T) -> T {
        T::tau() * x
    }
}
