//! **An edge's contact class, decided over the whole edge** (C7): whether
//! two faces cross along an edge, with one sign, or touch along all of
//! it. One reader, which every reader of the class consults: check 4's
//! fold ([`crate::edge_wedge_over`]), the must-carry rule
//! ([`crate::must_carry_over_edge`]), a shared row's certificate and the
//! first-order readings of the `Intersection` and `TangentIntersection`
//! certificates.
//!
//! A station proves its own point. Stations can refute a class, never
//! establish one for the stretch between them. A crease is an open
//! condition, so a bound on how far the faces' normals turn may carry a
//! sign across a stretch (`WedgeWalk::covers`, the means for a crease
//! this module's identities do not reach). A tangency is a closed
//! condition, proven only by bounding over the whole edge the angle
//! between the directions in which the faces leave it, seen along its own
//! tangent `C′`. With `N₊` and `N₋` the faces' normals about the edge,
//!
//! `w = (N₊ × N₋)·C′`,
//!
//! and `w / (|N₊|·|N₋|·|C′|)` is that angle's sine: its sign is the
//! crease's, its magnitude is what D1's band reads at a point, and an
//! enclosure of it decides.
//!
//! **Each face is compared with the edge, and never with the other
//! face.** A spline face `S` holds the edge `C` within the band at the
//! edge's own parameter ([`crate::PcurveCache`]), off it by `δ = C − S`.
//! With `b` falling smoothly from 1 at the edge to 0, `b′ = 0` there, the
//! face `S + δ·b` is within the band of `S` everywhere, holds the edge
//! exactly, and leaves it in the direction `D` that `S` does, so its
//! normal there is `C′ × D`: the angle read is that of two faces each
//! within the band of the one stored. How `δ` turns the stored row from
//! `C′` is no angle between the faces. A spline face whose image of the
//! edge is no iso row has no `D` of its chart's to read, and keeps its own
//! normal at a station. The means, chosen by the geometry
//! and never by the class the stations read:
//!
//! - **Two analytic faces along a line or a conic** ([`conic_first_cut`]):
//!   each face's normal field along the carrier ([`Field`]: its implicit
//!   gradient, or with the factor that vanishes at a chart singularity
//!   divided out, a cone's on a ruling and a spindle's on a meridian),
//!   composed with the carrier, written
//!   in the tangent half-angle `s = tan(φ/2)` of the conic's own angle
//!   (the parameter itself on a line), is a polynomial in `s`, so `w` is
//!   a trigonometric polynomial of known degree in the angle (at most 7
//!   for two tori). Its Bernstein form over a piece of the edge bounds it
//!   there.
//! - **A row of both faces' spline charts** ([`net_cover`]): the edge, a
//!   line or a spline, is one side of each chart's domain. `det(C′, D₊,
//!   D₋)`, each `D` that chart's derivative across its row, is a
//!   polynomial between the breakpoints of the three, bounded there by its
//!   Bernstein coefficients.
//! - **A spline wall's row against a plane** ([`plane_cover`]): the edge
//!   is one side of the wall's chart domain, and the plane's normal `n`
//!   is one vector everywhere, so `(N × n)·C′`, `N = C′ × D`, is the sine
//!   all along the edge, bounded as the row of two charts is.
//!
//! The cover is read piece by piece ([`decide_cover`]): a piece whose
//! sine is decided off zero is a crossing of that sign, one whose sine
//! is decided within the band touches, and one in between is halved.
//! Pieces that decide differently bracket a point where the contact turns
//! (D1's mixed edge), named by the cover's own points ([`CoverPoint`]).
//! An edge is an open cell: a piece that touches an end of the edge and
//! decides nothing is read one order down there ([`end_read`]): a crease
//! whose sine closes at that end is the edge's crease, and how its faces
//! close at the vertex, flat or folded, is the vertex's to read, not the
//! edge's. Each piece decides D1's margin `sin θ · r` over its own
//! stretch: a crossing at the arm's bound from below over the piece, a
//! touch at the reach's bounds as a station's is, each folded with the
//! analytic faces' arms over the piece ([`ContactArms`], [`AlongFaces`]).
//! A cone's arm along a ruling is a factor of the margin, exact, so an
//! apex the edge reaches is an end where the margin closes, read one
//! order down there as any closing crease is.

use std::borrow::Cow;

use geom_core::{Band, Decide, Indeterminate, Lever, Margin, NonzeroSign, Real, Sign, Vec3};

use geom::{Curve3, Surface};

/// The name each piece's crossing is decided under: the sine bounded off
/// zero, levered over the least arm over its piece.
pub const CONTACT_CROSSING: &str = "contact_crossing";

/// The name each piece's touch is decided under: the sine bounded within
/// the band, levered over the greatest arm over its piece.
pub const CONTACT_TOUCH: &str = "contact_touch";

/// The decision of which side of a cone's apex plane an end of a ruling
/// keeps ([`along`]).
pub const CONTACT_APEX: &str = "contact_ruling_apex";

/// The decision of whether a spindle's carrier is one of its meridians
/// ([`Field::Meridian`]).
pub const CONTACT_MERIDIAN: &str = "contact_meridian";

/// The row a touch is refused under where its readings at the reach's
/// bounds from below and from above disagree ([`crate::decide_at_reach`]).
pub const CONTACT_TOUCH_STRADDLE: &str = "contact_touch_straddle";

/// A touch's rows at the reach: a touch and a crossing are two actions.
const CONTACT_TOUCH_ROWS: crate::ReachRows<crate::EverySign> = crate::ReachRows {
    name: CONTACT_TOUCH,
    straddle: CONTACT_TOUCH_STRADDLE,
    acts: crate::EverySign,
};

/// The decision of an end piece's first order not zero ([`end_read`]):
/// the sine's quotient by that order at the end, bounded off zero.
pub const CONTACT_END_ORDER: &str = "contact_end_order";

/// The decision that the edge a spline wall holds as a row lies on the
/// plane it meets there ([`plane_cover`]): its distance from the plane,
/// bounded over each stretch, within the band.
pub const CONTACT_ROW_ON_PLANE: &str = "contact_row_on_plane";

/// The decision of which way an edge runs along a spline wall's row
/// ([`net_cover`]): the length it runs, signed.
pub const CONTACT_ROW_WAY: &str = "contact_row_way";

/// The decision of a breakpoint's place on the edge, against an end of it
/// or another curve's breakpoint ([`net_cover`]): the length of the edge
/// between them.
pub const CONTACT_ROW_SPAN: &str = "contact_row_span";

/// The refusal of an edge whose class turns on the order its curves'
/// breakpoints fall in, where that order is not decided ([`net_cover`]):
/// one pairing of the pieces there reads otherwise than the pieces beside
/// it.
pub const CONTACT_ROW_ORDER: &str = "contact_row_order";

/// The refusal of an edge with more pairings of its curves' pieces at one
/// place than are read ([`net_cover`]). It is a bound on the work and no
/// length in band.
pub const CONTACT_ROW_PAIRINGS: &str = "contact_row_pairings";

/// How many times the cover halves a piece it cannot decide.
const DEPTH: u8 = 10;

/// How many pieces the cover reads in all before it stops halving.
const READS: usize = 512;

/// How many pieces a conic's span is cut into first: a whole turn's
/// eighths, so each piece's half-angle stays within `tan(π/16)`.
const CONIC_PIECES: u32 = 8;

/// **A point of the reader's cover of an edge**: the cover's first cut
/// `piece` (a conic span's eighth, a line's whole span, or on a wall's row
/// the stretch between two breakpoints of the edge's curve or of a row),
/// at the fraction `num / 2^depth` along it, in the edge's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoverPoint {
    /// The first cut's index, in the cover's order.
    pub piece: u32,
    /// The fraction's numerator.
    pub num: u32,
    /// The fraction's power of two.
    pub depth: u8,
}

impl core::fmt::Display for CoverPoint {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let den = 1_u64 << self.depth;
        write!(f, "piece {} at {}/{}", self.piece, self.num, den)
    }
}

/// **The order a crease's faces close at, at an end of its edge** (C7).
///
/// It is decided as a distance between the faces, over the stretch of the
/// edge at that end that the reader settled: what the lower orders of the
/// dihedral's sine carry there is within ε, and with them set aside the
/// sine has the crease's sign over the whole stretch, one factor of the
/// distance from the end taken out for each order.
///
/// So a reader may take the crease's own sign at this order, to within ε.
/// It may not take the sine's derivative at the vertex: a slope that leans
/// the other way by less than ε over the stretch is conceded, and its size
/// is not kept.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CloseOrder {
    /// The sine's value at the end is conceded.
    First,
    /// Its value and its slope there are conceded. Pinned on stated forms
    /// alone: no pair of faces is known to close so.
    Second,
}

/// **Where a crease's faces close toward its edge's ends** (C7), where
/// both ends were read: at each, the order they close at with the crease's
/// own sign, or `None` where they are decided apart up to that end. Closed
/// there, the two faces are tangent at that vertex, flat or folded, to
/// within ε.
///
/// Both ends are read of every crease between two analytic faces along a
/// line or a conic. They are not kept of a crease beside a spline face,
/// which no reader asks, and not read of one its faces' turn bound carried
/// ([`crate::WedgeWalk`]), which no cover read: that crease holds no
/// `CreaseCloses` at all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CreaseCloses {
    /// At the span's start.
    pub start: Option<CloseOrder>,
    /// At the span's end.
    pub end: Option<CloseOrder>,
}

/// A crossing along the whole edge ([`Contact::Crossing`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Crossed {
    pub(crate) sign: NonzeroSign,
    /// `None` beside a spline face ([`CreaseCloses`]).
    pub(crate) closes: Option<CreaseCloses>,
}

/// What the reader decided of the contact along the whole edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Contact<T> {
    /// The faces cross along all of its interior: `w` is of this sign
    /// throughout, in the faces' chart normals and the carrier's
    /// direction, or closes at an end read one order down there
    /// ([`end_read`]) with that sign.
    Crossing(Crossed),
    /// The faces touch along all of it.
    Touching,
    /// The contact turns inside the edge: between `from` and `to` (carrier
    /// parameters `params`) the cover read two classes, or two signs.
    Mixed {
        /// Where the stretch the reader could not split starts.
        from: CoverPoint,
        /// Where it ends.
        to: CoverPoint,
        /// The stretch's ends on the carrier's parameter.
        params: (T, T),
        /// Two crossings of opposite sign, rather than a crossing beside
        /// a touch.
        sign: bool,
    },
    /// The faces cross along all of it, the crossing's sign changing only
    /// where two pieces of the cover abut, first `at`: a knot where a
    /// spline chart's partials jump, across which the sine jumps with
    /// them rather than passing through zero. A sine continuous there
    /// could not read definitely of both signs on two closed pieces that
    /// share a point, so no touch lies between them.
    Crossings {
        /// The first point where the sign changes.
        at: CoverPoint,
    },
}

/// **The levers the caller holds over the whole edge**: a crossing's
/// arm from below, a touch's reach as a station's touch is
/// ([`crate::decide_at_reach`]). The cover folds each analytic face's own
/// curvature arm into them over each piece ([`AlongFaces`]), so a piece
/// is decided at the arm over its own stretch, D1's margin `sin θ · r`
/// read where it varies, and neither is decided at an arm the piece does
/// not reach.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ContactArms<'r, T: Real> {
    /// The arm a crossing is decided over, from below over the edge:
    /// the reach's, folded with a spline face's chart arm. `None` where
    /// none is read, and no crossing is decided. Read only where a
    /// piece's touch is not decided.
    pub(crate) crossing: LazyArm<'r, T>,
    /// The reach a touch is decided over.
    pub(crate) touching: crate::ReachBounds<'r, T>,
}

/// **The analytic faces a cover is read between, along its carrier**:
/// each face's curvature arm is bounded over each piece's own stretch
/// ([`crate::curvature_arm::arms_along`]), except a cone's along a line.
/// A line on a cone is a ruling, along which the cone's arm, its parallel
/// radius `r(t) = |t − t_apex|·|v⊥|`, is affine in the piece's parameter
/// and is held exactly, as a factor of the piece's margin
/// ([`Piece::first`]), so the margin closes exactly where the ruling
/// reaches the apex.
#[derive(Clone, Copy)]
pub(crate) struct AlongFaces<'a, T: Real> {
    faces: [&'a Surface<T>; 2],
    carrier: &'a Curve3<T>,
    span: (T, T),
}

impl<T: Decide> AlongFaces<'_, T> {
    /// The faces' arms over `p`'s stretch, from below and from above,
    /// each the least over the faces it bounds (`None` where no face
    /// bounds one); `None` where a face's is not read.
    fn over(self, p: &Piece<T>) -> Option<Bounds<T>> {
        let (a, b) = (p.param(p.num), p.param(p.num + 1));
        self.over_stretch((a.min(b), a.max(b)))
    }

    /// The faces' arms over the whole edge ([`Self::over`]).
    fn over_edge(self) -> Option<Bounds<T>> {
        self.over_stretch(self.span)
    }

    fn over_stretch(self, piece: (T, T)) -> Option<Bounds<T>> {
        let ruling = matches!(self.carrier, Curve3::Line(_));
        self.faces
            .into_iter()
            .filter(|face| !(ruling && matches!(face, Surface::Cone { .. })))
            .try_fold((None, None), |(lo, hi): Bounds<T>, face| {
                // Only a cone's arm varies along the carrier; any other
                // face's is one over every stretch, the edge's.
                let stretch = match face {
                    Surface::Cone { .. } => piece,
                    _ => self.span,
                };
                let (l, h) = crate::curvature_arm::arms_along(face, self.carrier, stretch)?;
                Some((
                    Some(lo.map_or(l, |lo| lo.min(l))),
                    Some(hi.map_or(h, |hi| hi.min(h))),
                ))
            })
    }
}

/// An arm bounded from below and from above, each `None` where nothing
/// bounds it.
type Bounds<T> = (Option<Lever<T>>, Option<Lever<T>>);

impl<T: Real> core::fmt::Debug for AlongFaces<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("AlongFaces")
    }
}

/// **An arm read once, when first asked**: a spline face's bound walks
/// its chart, which a cover that decides only touches never needs. An arm
/// already in hand is held as it is ([`LazyArm::known`]).
#[derive(Clone, Copy)]
pub(crate) enum LazyArm<'r, T: Real> {
    /// The arm, in hand.
    Known(Lever<T>),
    /// The arm `read` returns, read into `cell` on first use.
    Deferred {
        cell: &'r core::cell::OnceCell<Option<Lever<T>>>,
        read: &'r dyn Fn() -> Option<Lever<T>>,
    },
}

impl<'r, T: Real> LazyArm<'r, T> {
    /// The arm `read` returns, read into `cell` on first use.
    pub(crate) fn new(
        cell: &'r core::cell::OnceCell<Option<Lever<T>>>,
        read: &'r dyn Fn() -> Option<Lever<T>>,
    ) -> Self {
        Self::Deferred { cell, read }
    }

    /// The arm `arm`, with nothing left to read.
    pub(crate) fn known(arm: Lever<T>) -> Self {
        Self::Known(arm)
    }

    /// The arm, read now if it has not been.
    pub(crate) fn get(self) -> Option<Lever<T>> {
        match self {
            Self::Known(arm) => Some(arm),
            Self::Deferred { cell, read } => *cell.get_or_init(read),
        }
    }
}

impl<T: Real> core::fmt::Debug for LazyArm<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Self::Known(arm) => f.debug_tuple("LazyArm").field(arm).finish(),
            Self::Deferred { cell, .. } => f.debug_tuple("LazyArm").field(&cell.get()).finish(),
        }
    }
}

// ---------------------------------------------------------------------
// Bernstein forms
// ---------------------------------------------------------------------

/// A polynomial in Bernstein form over a piece, `x ∈ [0, 1]`.
#[derive(Clone, Debug)]
pub(crate) struct Bern<T>(Vec<T>);

/// `C(n, k)` at `T` ([`geom_core::spline::pieces::binomial`]): exact for
/// every degree a Bernstein product forms ([`Bern::times`]).
fn binomial<T: Real>(n: usize, k: usize) -> T {
    // from_f64: owed(from-f64-sites-the-split-left-on-the-bare-door) — a count held as f64:
    //   an exact binomial integer (a Bernstein product's weight; `row_product`'s degree cap
    //   keeps every one below 2^53)
    T::from_f64(geom_core::spline::pieces::binomial(n, k))
}

impl<T: Real> Bern<T> {
    /// The constant `c`.
    pub(crate) fn constant(c: T) -> Self {
        Self(vec![c])
    }

    /// The line from `a` at `x = 0` to `b` at `x = 1`.
    pub(crate) fn line(a: T, b: T) -> Self {
        Self(vec![a, b])
    }

    fn degree(&self) -> usize {
        self.0.len() - 1
    }

    /// The same polynomial at degree `n`, at least its own.
    fn elevated(&self, n: usize) -> Cow<'_, [T]> {
        let mut c = Cow::Borrowed(self.0.as_slice());
        while c.len() - 1 < n {
            let m = c.len();
            let up = T::integer(m);
            let next = (0..=m)
                .map(|i| {
                    let a = if i == 0 {
                        T::zero()
                    } else {
                        c[i - 1] * T::integer(i)
                    };
                    let b = if i == m {
                        T::zero()
                    } else {
                        c[i] * T::integer(m - i)
                    };
                    (a + b) / up
                })
                .collect();
            c = Cow::Owned(next);
        }
        c
    }

    fn zip(&self, o: &Self, f: impl Fn(T, T) -> T) -> Self {
        let n = self.degree().max(o.degree());
        let (a, b) = (self.elevated(n), o.elevated(n));
        Self(a.iter().zip(b.iter()).map(|(&x, &y)| f(x, y)).collect())
    }

    pub(crate) fn plus(&self, o: &Self) -> Self {
        self.zip(o, |x, y| x + y)
    }

    pub(crate) fn minus(&self, o: &Self) -> Self {
        self.zip(o, |x, y| x - y)
    }

    pub(crate) fn scaled(&self, k: T) -> Self {
        Self(self.0.iter().map(|&c| c * k).collect())
    }

    /// The product, of degree the sum of the two
    /// ([`geom_core::spline::derivative::row_product`]). `None` past the degree at
    /// which its binomials are exact, where the cover is not formed.
    pub(crate) fn times(&self, o: &Self) -> Option<Self> {
        geom_core::spline::derivative::row_product(&self.0, &o.0).map(Self)
    }

    /// The derivative in `x`, a degree lower.
    pub(crate) fn derivative(&self) -> Self {
        let n = self.degree();
        if n == 0 {
            return Self::constant(T::zero());
        }
        let k = T::integer(n);
        Self(self.0.windows(2).map(|w| (w[1] - w[0]) * k).collect())
    }

    /// The two halves at `x = 1/2`, each on its own `[0, 1]` (de Casteljau).
    fn halves(&self) -> (Self, Self) {
        self.split_at(T::from_f64(0.5))
    }

    /// The pieces over `[0, x]` and `[x, 1]`, each on its own `[0, 1]`.
    pub(crate) fn split_at(&self, x: T) -> (Self, Self) {
        let n = self.0.len();
        let mut row = self.0.clone();
        let mut left = Vec::with_capacity(n);
        let mut right = Vec::with_capacity(n);
        left.push(row[0]);
        right.push(row[n - 1]);
        for level in 1..n {
            for i in 0..n - level {
                row[i] = row[i] + (row[i + 1] - row[i]) * x;
            }
            left.push(row[0]);
            right.push(row[n - 1 - level]);
        }
        right.reverse();
        (Self(left), Self(right))
    }

    /// The form over `[a, b]` of its `[0, 1]`, on that stretch's own
    /// `[0, 1]`: coefficient `k` is the blossom at `n − k` times `a` and `k`
    /// times `b`, so a stretch of no length is the value there.
    fn over(&self, a: T, b: T) -> Self {
        let n = self.degree();
        Self(
            (0..=n)
                .map(|k| {
                    let mut row = self.0.clone();
                    for level in 1..=n {
                        let x = if level <= n - k { a } else { b };
                        for i in 0..=n - level {
                            row[i] = row[i] + (row[i + 1] - row[i]) * x;
                        }
                    }
                    row[0]
                })
                .collect(),
        )
    }

    /// The least and the greatest coefficient: the polynomial's values
    /// over the piece lie between them (the convex-hull property).
    fn hull(&self) -> (T, T) {
        let first = (self.0[0], self.0[0]);
        self.0
            .iter()
            .skip(1)
            .fold(first, |(lo, hi), &c| (lo.min(c), hi.max(c)))
    }
}

/// A vector of Bernstein forms, componentwise.
pub(crate) type BVec<T> = [Bern<T>; 3];

/// The constant vector `v`.
pub(crate) fn bvec_const<T: Real>(v: Vec3<T>) -> BVec<T> {
    [v.x, v.y, v.z].map(Bern::constant)
}

/// `v·b`, a constant vector times a scalar form.
pub(crate) fn bvec_along<T: Real>(v: Vec3<T>, b: &Bern<T>) -> BVec<T> {
    [b.scaled(v.x), b.scaled(v.y), b.scaled(v.z)]
}

pub(crate) fn bvec_plus<T: Real>(a: &BVec<T>, b: &BVec<T>) -> BVec<T> {
    core::array::from_fn(|k| a[k].plus(&b[k]))
}

pub(crate) fn bvec_minus<T: Real>(a: &BVec<T>, b: &BVec<T>) -> BVec<T> {
    core::array::from_fn(|k| a[k].minus(&b[k]))
}

/// Each component times the scalar form `b`.
pub(crate) fn bvec_times<T: Real>(a: &BVec<T>, b: &Bern<T>) -> Option<BVec<T>> {
    Some([a[0].times(b)?, a[1].times(b)?, a[2].times(b)?])
}

pub(crate) fn bvec_dot<T: Real>(a: &BVec<T>, b: &BVec<T>) -> Option<Bern<T>> {
    Some(
        a[0].times(&b[0])?
            .plus(&a[1].times(&b[1])?)
            .plus(&a[2].times(&b[2])?),
    )
}

pub(crate) fn bvec_cross<T: Real>(a: &BVec<T>, b: &BVec<T>) -> Option<BVec<T>> {
    Some([
        a[1].times(&b[2])?.minus(&a[2].times(&b[1])?),
        a[2].times(&b[0])?.minus(&a[0].times(&b[2])?),
        a[0].times(&b[1])?.minus(&a[1].times(&b[0])?),
    ])
}

/// `a·u` for a constant vector `u`.
fn bvec_dot_const<T: Real>(a: &BVec<T>, u: Vec3<T>) -> Bern<T> {
    a[0].scaled(u.x)
        .plus(&a[1].scaled(u.y))
        .plus(&a[2].scaled(u.z))
}

// ---------------------------------------------------------------------
// The cover
// ---------------------------------------------------------------------

/// How a first cut's `x ∈ [0, 1]` maps to the carrier's parameter.
#[derive(Clone, Copy, Debug)]
pub(crate) enum ParamMap<T> {
    /// `t = t0 + (t1 − t0)·x`.
    Affine(T, T),
    /// `t = c + 2·atan(τ·(2x − 1))`: a conic's half-angle about `c`.
    HalfAngle(T, T),
}

impl<T: Real> ParamMap<T> {
    fn at(self, x: T) -> T {
        match self {
            Self::Affine(t0, t1) => t0 + (t1 - t0) * x,
            Self::HalfAngle(c, tau) => {
                let s = tau * (x + x - T::one());
                c + (s.atan() + s.atan())
            }
        }
    }
}

/// **One piece of the cover**: on it the dihedral's sine is
/// `sine · √(Π up / Π down)`, each a Bernstein form over the piece, every
/// factor of `up` and `down` nonnegative.
#[derive(Clone, Debug)]
pub(crate) struct Piece<T> {
    /// The first cut it lies in.
    origin: u32,
    /// Its place in that cut: `[num, num + 1] / 2^depth`.
    num: u32,
    depth: u8,
    map: ParamMap<T>,
    sine: Bern<T>,
    up: Vec<Bern<T>>,
    down: Vec<Bern<T>>,
    /// Each cone's arm along the ruling the piece lies on.
    rulings: Vec<Ruling<T>>,
    /// Whether it is one of several pairings of the pieces beside an open
    /// cut ([`stretches`]), not all of which the edge holds: it stands only
    /// where it reads as the pieces on either side do.
    open: bool,
}

/// **A cone's arm along a ruling, over a piece** ([`AlongFaces`]): the
/// lever `arm`, its parallel radius at the first cut's end farther from
/// the apex, times `scale`, the radius over it there, a Bernstein form
/// in `[0, 1]` exact along the ruling; and the piece's end at the apex,
/// where the piece keeps it.
#[derive(Clone, Debug)]
struct Ruling<T> {
    scale: Bern<T>,
    arm: Lever<T>,
    apex: Option<End>,
}

impl<T: Real> Piece<T> {
    /// A first cut `origin` of the cover, mapped to the carrier by `map`.
    pub(crate) fn first(
        origin: u32,
        map: ParamMap<T>,
        sine: Bern<T>,
        (up, down): (Vec<Bern<T>>, Vec<Bern<T>>),
    ) -> Self {
        Self {
            origin,
            num: 0,
            depth: 0,
            map,
            sine,
            up,
            down,
            rulings: Vec::new(),
            open: false,
        }
    }

    fn halves(&self) -> [Self; 2] {
        let (s0, s1) = self.sine.halves();
        let split =
            |f: &[Bern<T>]| -> (Vec<Bern<T>>, Vec<Bern<T>>) { f.iter().map(Bern::halves).unzip() };
        let (u0, u1) = split(&self.up);
        let (d0, d1) = split(&self.down);
        let (r0, r1): (Vec<_>, Vec<_>) = self
            .rulings
            .iter()
            .map(|r| {
                let (a, b) = r.scale.halves();
                let (arm, apex) = (r.arm, r.apex);
                (
                    Ruling {
                        scale: a,
                        arm,
                        apex: apex.filter(|&end| end == End::Start),
                    },
                    Ruling {
                        scale: b,
                        arm,
                        apex: apex.filter(|&end| end == End::Finish),
                    },
                )
            })
            .unzip();
        let half = |num, sine, up, down, rulings| Self {
            origin: self.origin,
            num,
            depth: self.depth + 1,
            map: self.map,
            sine,
            up,
            down,
            rulings,
            open: self.open,
        };
        [
            half(2 * self.num, s0, u0, d0, r0),
            half(2 * self.num + 1, s1, u1, d1, r1),
        ]
    }

    fn start(&self) -> CoverPoint {
        CoverPoint {
            piece: self.origin,
            num: self.num,
            depth: self.depth,
        }
    }

    fn end(&self) -> CoverPoint {
        CoverPoint {
            piece: self.origin,
            num: self.num + 1,
            depth: self.depth,
        }
    }

    /// The carrier's parameter at a fraction `num/2^depth` of its cut.
    fn param(&self, num: u32) -> T {
        let x = T::integer(num) / T::integer(1_u64 << self.depth);
        self.map.at(x)
    }

    /// Where it ends in the edge's order: the next piece's [`Self::key`]
    /// where the two abut.
    fn end_key(&self) -> (u32, u64) {
        let end = u64::from(self.num + 1) << (u32::from(DEPTH) - u32::from(self.depth));
        if end == 1_u64 << DEPTH {
            (self.origin + 1, 0)
        } else {
            (self.origin, end)
        }
    }

    /// Its place in the edge's order.
    fn key(&self) -> (u32, u64) {
        (
            self.origin,
            u64::from(self.num) << (u32::from(DEPTH) - u32::from(self.depth)),
        )
    }
}

/// Which end of a piece a reading one order down is taken at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    /// `x = 0`.
    Start,
    /// `x = 1`.
    Finish,
}

/// What a piece read one order down at an end of the edge
/// ([`end_read`]).
#[derive(Clone, Copy, Debug)]
struct EndRead {
    /// The crossing's.
    sign: NonzeroSign,
    /// The order the faces close at there; `None` where only a cone's arm
    /// closes, at its apex, and the faces stay apart.
    order: Option<CloseOrder>,
}

/// One piece's reading.
#[derive(Clone, Copy, Debug)]
enum PieceRead {
    Crossing(NonzeroSign),
    /// A crossing read one order down at an end of the edge
    /// ([`end_read`]).
    Closing(End, EndRead),
    Touching,
    Undecided(Indeterminate),
}

impl PieceRead {
    /// The crossing's sign, read whole or one order down.
    fn crossing(self) -> Option<NonzeroSign> {
        match self {
            Self::Crossing(sign) | Self::Closing(_, EndRead { sign, .. }) => Some(sign),
            Self::Touching | Self::Undecided(_) => None,
        }
    }

    fn same(self, other: Self) -> bool {
        match (self, other) {
            (Self::Touching, Self::Touching) => true,
            _ => matches!(
                (self.crossing(), other.crossing()),
                (Some(a), Some(b)) if a == b
            ),
        }
    }
}

/// The piece's `√(Π up / Π down)` bounded from below and from above.
fn norm_bounds<T: Real>(p: &Piece<T>) -> (T, T) {
    let zero = T::zero();
    let product = |f: &[Bern<T>]| {
        f.iter().fold((T::one(), T::one()), |(lo, hi), b| {
            let (l, h) = b.hull();
            (lo * l.max(zero), hi * h)
        })
    };
    let (ulo, uhi) = product(&p.up);
    let (dlo, dhi) = product(&p.down);
    ((ulo / dhi).sqrt(), (uhi / dlo).sqrt())
}

/// A form's bounds over a piece whose norm `√(Π up / Π down)` lies in
/// `(least, most)`: from below where it is positive, from below where it
/// is negative (negated), and in magnitude from above.
fn form_bounds<T: Real>(form: &Bern<T>, (least, most): (T, T)) -> (T, T, T) {
    let (lo, hi) = form.hull();
    (lo * least, -(hi * least), lo.abs().max(hi.abs()) * most)
}

/// A piece's sine bounded as [`form_bounds`] bounds it.
fn sine_bounds<T: Real>(p: &Piece<T>) -> (T, T, T) {
    form_bounds(&p.sine, norm_bounds(p))
}

/// **The arm a factor's crossing is decided over**: the caller's arm
/// folded with the faces' over the piece, or none where a face's is not
/// read.
#[derive(Clone, Copy, Debug)]
enum CrossingArm<'r, T: Real> {
    Unread,
    Folded(LazyArm<'r, T>, Option<Lever<T>>),
}

impl<T: Real> CrossingArm<'_, T> {
    fn get(self) -> Option<Lever<T>> {
        match self {
            Self::Unread => None,
            Self::Folded(arm, fold) => {
                let arm = arm.get()?;
                Some(fold.map_or(arm, |f| arm.min(f)))
            }
        }
    }
}

/// **One factor of a piece's margin**, D1's `sin θ · r` with `r` the
/// least of the faces' arms and the reach: the sine levered at every arm
/// but a cone's along a ruling, or, for each such cone, the sine times
/// its arm's exact scale ([`Ruling`]) levered at that arm. The margin is
/// the least of its factors', so it is decided off zero where every
/// factor is, and within the band where any one is.
#[derive(Clone, Debug)]
struct Factor<'r, T: Real> {
    form: Bern<T>,
    crossing: CrossingArm<'r, T>,
    touching: crate::ReachBounds<'r, T>,
    /// The ends it is read one order down at.
    closes: Closes,
}

/// Where a factor is read one order down ([`end_read`]).
#[derive(Clone, Copy, Debug)]
enum Closes {
    /// The sine's, at either end of the edge, as C7 reads a closing
    /// crease.
    EitherEnd,
    /// A ruling's, only at the apex, where its arm closes; `None` where
    /// the piece does not reach it.
    Apex(Option<End>),
}

impl<T: Real> Factor<'_, T> {
    fn closes_at(&self, end: End) -> bool {
        match self.closes {
            Closes::EitherEnd => true,
            Closes::Apex(apex) => apex == Some(end),
        }
    }
}

/// **A piece's factors** ([`Factor`]): its sine at the caller's arms
/// folded with its analytic faces' over its own stretch, then one per
/// ruling it lies on.
fn factors<'r, T: Decide>(
    p: &Piece<T>,
    arms: ContactArms<'r, T>,
    faces: Option<AlongFaces<'_, T>>,
) -> Vec<Factor<'r, T>> {
    let (crossing, touching) = match faces.map(|faces| faces.over(p)) {
        None => (CrossingArm::Folded(arms.crossing, None), arms.touching),
        Some(None) => (CrossingArm::Unread, arms.touching),
        Some(Some((lo, hi))) => (
            CrossingArm::Folded(arms.crossing, lo),
            hi.map_or(arms.touching, |hi| arms.touching.folded(hi)),
        ),
    };
    let base = Factor {
        form: p.sine.clone(),
        crossing,
        touching,
        closes: Closes::EitherEnd,
    };
    let rulings = p.rulings.iter().map(|r| match p.sine.times(&r.scale) {
        Some(form) => Factor {
            form,
            crossing: CrossingArm::Folded(LazyArm::known(r.arm), None),
            touching: crate::ReachBounds::exact(r.arm),
            closes: Closes::Apex(r.apex),
        },
        // Past the product's degree cap the sine stands at the arm's
        // bound from above, which decides no crossing.
        None => Factor {
            form: p.sine.clone(),
            crossing: CrossingArm::Unread,
            touching: crate::ReachBounds::exact(r.arm),
            closes: Closes::Apex(None),
        },
    });
    core::iter::once(base).chain(rulings).collect()
}

/// **A sine's magnitude decided within the band at the touch's reach**:
/// at its bound from below, and a Zero there again at its bound from above
/// ([`crate::decide_at_reach`]), as a station's touch is.
fn touch<T: Decide>(
    magnitude: T,
    touching: crate::ReachBounds<'_, T>,
    band: Band,
) -> Result<geom_core::k_stats::Magnitude, Indeterminate> {
    let decided = crate::decide_at_reach(
        CONTACT_TOUCH_ROWS,
        crate::Levered::first(magnitude),
        touching,
        band,
    )?;
    Ok(match decided.sign {
        Sign::Zero => geom_core::k_stats::Magnitude::Zero,
        Sign::Positive | Sign::Negative => geom_core::k_stats::Magnitude::Positive,
    })
}

/// A factor's touch ([`touch`]).
fn factor_touch<T: Decide>(
    f: &Factor<'_, T>,
    norms: (T, T),
    band: Band,
) -> Result<geom_core::k_stats::Magnitude, Indeterminate> {
    touch(form_bounds(&f.form, norms).2, f.touching, band)
}

/// A factor decided off zero with `sign` at its crossing arm.
///
/// # Errors
///
/// The decision's escalation, or the arm unread.
fn factor_crosses<T: Decide>(
    f: &Factor<'_, T>,
    sign: Sign,
    norms: (T, T),
    band: Band,
) -> Result<(), Indeterminate> {
    let (positive, negative, _) = form_bounds(&f.form, norms);
    let x = match sign {
        Sign::Negative => negative,
        Sign::Positive | Sign::Zero => positive,
    };
    let arm = f
        .crossing
        .get()
        .ok_or_else(|| crate::dihedral_side::unread(CONTACT_CROSSING, band))?;
    crate::dihedral::decide_positive(CONTACT_CROSSING, Margin::levered(x, arm), band).map(|_| ())
}

/// **The crossing's sign over `factors`**: positive, then negative, each
/// where every factor is decided off zero with it ([`factor_crosses`]).
/// The reader door's question, which records its answer once, under the
/// name of the one decision each attempt takes. A crossing piece's
/// verdict takes those decisions again at the sign this answered
/// ([`record`]), outside the door: the same question, answered.
fn crossing_sign<T: Decide>(
    factors: &[Factor<'_, T>],
    norms: (T, T),
    band: Band,
) -> Option<NonzeroSign> {
    let read = geom_core::k_stats::read_in_turn(
        CONTACT_CROSSING,
        [Sign::Positive, Sign::Negative],
        |sign| {
            Ok::<_, core::convert::Infallible>(
                factors
                    .iter()
                    .try_for_each(|f| factor_crosses(f, sign, norms, band))
                    .map(|()| sign)
                    .map_err(|cause| geom_core::k_stats::Ended {
                        ending: cause.into(),
                        report: (),
                    }),
            )
        },
    );
    match read {
        Ok(Ok(Sign::Positive)) => Some(NonzeroSign::Positive),
        Ok(Ok(Sign::Negative)) => Some(NonzeroSign::Negative),
        _ => None,
    }
}

/// **One piece's class**: a touch where any factor of its margin is
/// decided within the band at its touch's reach, a crossing where every
/// factor is decided off zero, of one sign, at its crossing arm, else
/// undecided with the first touch's escalation.
fn classify<T: Decide>(
    p: &Piece<T>,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> PieceRead {
    let factors = factors(p, arms, faces);
    let norms = norm_bounds(p);
    // A touch decided at the reach rules out a crossing at the crossing's
    // arm, which is no longer than the reach's bound from below: so the
    // touch is asked first, and the crossing's arm read only past it.
    let mut cause = None;
    for f in &factors {
        match factor_touch(f, norms, band) {
            Ok(geom_core::k_stats::Magnitude::Zero) => return PieceRead::Touching,
            Ok(geom_core::k_stats::Magnitude::Positive) => {}
            Err(escalation) => {
                cause.get_or_insert(escalation);
            }
        }
    }
    if let Some(sign) = crossing_sign(&factors, norms, band) {
        return PieceRead::Crossing(sign);
    }
    PieceRead::Undecided(
        cause.unwrap_or_else(|| crate::dihedral_side::unread(CONTACT_CROSSING, band)),
    )
}

/// **A factor of a piece that touches an end of the edge, read one order
/// down there** (C7): the form's lower orders at the end conceded at the
/// band, as a distance within ε of the vertex (their part of the form
/// bounded over the piece and decided a touch at `conceding`),
/// and the quotient by the next order decided off zero
/// (`"contact_end_order"`), with the crease's sign. Order one, then two.
/// In Bernstein form the quotient is exact:
/// `Bᵢⁿ(x) = C(n,i)/C(n−k,i−k)·xᵏ·Bᵢ₋ₖⁿ⁻ᵏ(x)` for `i ≥ k`. Answers the
/// sign and the order it was read at; `None` where the lower orders are not
/// conceded or the quotient is not decided by order two.
fn end_read_factor<T: Decide>(
    f: &Factor<'_, T>,
    conceding: crate::ReachBounds<'_, T>,
    (least, most): (T, T),
    end: End,
    band: Band,
) -> Option<(NonzeroSign, CloseOrder)> {
    let arm = f.crossing.get()?;
    let coefficients: Vec<T> = match end {
        End::Start => f.form.0.clone(),
        End::Finish => f.form.0.iter().rev().copied().collect(),
    };
    let n = coefficients.len() - 1;
    for (order, named) in [(1, CloseOrder::First), (2, CloseOrder::Second)] {
        if order > n {
            break;
        }
        let lower = coefficients[..order]
            .iter()
            .fold(T::zero(), |m, b| m.max(b.abs()));
        if !matches!(
            touch(lower * most, conceding, band),
            Ok(geom_core::k_stats::Magnitude::Zero)
        ) {
            return None;
        }
        let quotient = Bern(
            (0..=n - order)
                .map(|j| {
                    coefficients[j + order] * binomial::<T>(n, j + order)
                        / binomial::<T>(n - order, j)
                })
                .collect(),
        );
        let (lo, hi) = quotient.hull();
        // The quotient's sign, tried positive (its least bounded off zero)
        // and then negative (its greatest): the reader door's question,
        // which records its answer once. Every `CONTACT_END_ORDER`
        // decision is one of its attempts, so the door's name is the
        // decision's.
        let read = geom_core::k_stats::read_in_turn(
            CONTACT_END_ORDER,
            [(Sign::Positive, lo), (Sign::Negative, -hi)],
            |(sign, x)| {
                Ok::<_, core::convert::Infallible>(
                    crate::dihedral::decide_positive(
                        CONTACT_END_ORDER,
                        Margin::levered(x * least, arm),
                        band,
                    )
                    .map(|_| sign)
                    .map_err(|cause| geom_core::k_stats::Ended {
                        ending: cause.into(),
                        report: (),
                    }),
                )
            },
        );
        match read {
            Ok(Ok(Sign::Positive)) => return Some((NonzeroSign::Positive, named)),
            Ok(Ok(Sign::Negative)) => return Some((NonzeroSign::Negative, named)),
            // Neither sign answered at this order: the next order is read,
            // or the piece stays undecided.
            _ => {}
        }
    }
    None
}

/// **A piece that touches an end of the edge, read one order down
/// there** (C7): each factor of its margin read one order down at the end
/// ([`end_read_factor`]), or decided off zero over the piece where it
/// does not close there, every one with one sign. A cone's arm along a
/// ruling closes exactly at its apex, so its factor is read one order
/// down there, and only there. `None` where a factor is neither, or two
/// read opposite signs.
fn end_read<T: Decide>(
    p: &Piece<T>,
    end: End,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> Option<EndRead> {
    let norms = norm_bounds(p);
    // The sine's lower orders are conceded at the edge's arms, not the
    // piece's: an arm alone closes no end but a ruling's at its apex, so
    // a face's arm shrinking toward an end concedes nothing the edge's
    // arms do not.
    let edge_touching = match faces.map(AlongFaces::over_edge) {
        Some(Some((_, Some(hi)))) => arms.touching.folded(hi),
        _ => arms.touching,
    };
    let (mut sign, mut order) = (None, None);
    for f in &factors(p, arms, faces) {
        let conceding = match f.closes {
            Closes::EitherEnd => edge_touching,
            Closes::Apex(_) => f.touching,
        };
        let one_down = f
            .closes_at(end)
            .then(|| end_read_factor(f, conceding, norms, end, band));
        let read = match one_down.flatten() {
            Some((read, at)) => {
                if matches!(f.closes, Closes::EitherEnd) {
                    order = Some(at);
                }
                read
            }
            None => crossing_sign(core::slice::from_ref(f), norms, band)?,
        };
        if sign.is_some_and(|s| s != read) {
            return None;
        }
        sign = Some(read);
    }
    sign.map(|sign| EndRead { sign, order })
}

/// **What a piece's verdict is recorded by**: the margin its crossing is
/// decided at (the least of its factors' at their arms), or its sine's
/// magnitude for a touch. The cover records the least crossing's and the
/// greatest touch's.
fn crossing_margin<T: Decide>(
    p: &Piece<T>,
    sign: NonzeroSign,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
) -> T {
    let norms = norm_bounds(p);
    factors(p, arms, faces)
        .iter()
        .map(|f| {
            let (positive, negative, _) = form_bounds(&f.form, norms);
            let x = match sign {
                NonzeroSign::Positive => positive,
                NonzeroSign::Negative => negative,
            };
            f.crossing
                .get()
                .map_or_else(T::zero, |arm| x * arm.length())
        })
        .reduce(T::min)
        .unwrap_or_else(T::zero)
}

/// Records, in the caller's frame, the decisions that read `p` as `got`:
/// its crossing's, its touch's, or its reading one order down. A touch
/// records only `touched`, the factor it was decided by (found aside by
/// the caller), never the factors before it left undecided.
fn record<T: Decide>(
    p: &Piece<T>,
    got: PieceRead,
    touched: Option<usize>,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) {
    // Each decision is the piece's reading again, already taken detached:
    // recorded here, its outcome is that reading's.
    let norms = norm_bounds(p);
    match got {
        PieceRead::Closing(end, _) => {
            let _recorded = end_read(p, end, arms, faces, band);
        }
        PieceRead::Crossing(sign) => {
            let sign = match sign {
                NonzeroSign::Positive => Sign::Positive,
                NonzeroSign::Negative => Sign::Negative,
            };
            for f in &factors(p, arms, faces) {
                let _recorded = factor_crosses(f, sign, norms, band);
            }
        }
        PieceRead::Touching => {
            let factors = factors(p, arms, faces);
            if let Some(f) = touched.and_then(|k| factors.get(k)) {
                let _recorded = factor_touch(f, norms, band);
            }
        }
        PieceRead::Undecided(_) => {
            for f in &factors(p, arms, faces) {
                if let Ok(geom_core::k_stats::Magnitude::Zero) = factor_touch(f, norms, band) {
                    break;
                }
            }
        }
    }
}

/// **A pairing that reads otherwise than the pieces beside its cut decides
/// nothing** ([`Piece::open`]): the edge may not hold it, so it refutes no
/// class, and it may, so none is established over it. Nor does a pairing
/// with no piece beside it, on an edge that is one open cut.
fn settle_open<T: Decide>(read: &mut [(Piece<T>, PieceRead)], band: Band) {
    for k in 0..read.len() {
        if !read[k].0.open {
            continue;
        }
        let beside: Vec<&(Piece<T>, PieceRead)> = [
            read[..k].iter().rev().find(|(p, _)| !p.open),
            read[k + 1..].iter().find(|(p, _)| !p.open),
        ]
        .into_iter()
        .flatten()
        .collect();
        let agree = !beside.is_empty() && beside.iter().all(|(_, got)| got.same(read[k].1));
        if !agree {
            read[k].1 = PieceRead::Undecided(crate::dihedral_side::unread(CONTACT_ROW_ORDER, band));
        }
    }
}

/// **The contact over a cover** (module docs): every first cut read,
/// each piece that decides nothing halved up to [`DEPTH`] times within
/// [`READS`] reads in all, a piece that touches an end of the edge read
/// one order down there first ([`end_read`]), each piece at the arms
/// over its own stretch (`faces`, where the cover lies between analytic
/// faces). Pieces are explored with their decisions detached; the
/// verdict's own decisions are then recorded: the least crossing's, each
/// end's reading and the greatest touch's, or the two pieces that
/// disagree.
///
/// # Errors
///
/// The escalation of the first piece left undecided, where no two
/// decided pieces disagree.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: each piece is explored aside and its recording dropped; the verdict's own decisions are taken again in the caller's frame (`record`), a touch's deciding factor found aside first, and an undecided piece's escalation is returned"
)]
pub(crate) fn decide_cover<T: Decide>(
    first: Vec<Piece<T>>,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> Result<Contact<T>, Indeterminate> {
    let origins = first.iter().map(|p| p.origin);
    let (Some(first_origin), Some(last_origin)) = (origins.clone().min(), origins.max()) else {
        return Err(crate::dihedral_side::unread(CONTACT_TOUCH, band));
    };
    // The ends of the edge a piece touches, in the cover's order.
    let ends = |p: &Piece<T>| {
        // A pairing need not be the edge's, so it closes no end of it.
        if p.open {
            return [None, None];
        }
        let start = (p.origin == first_origin && p.num == 0).then_some(End::Start);
        let finish = (p.origin == last_origin && u64::from(p.num) + 1 == 1_u64 << p.depth)
            .then_some(End::Finish);
        [start, finish]
    };
    let mut queue: std::collections::VecDeque<Piece<T>> = first.into();
    let mut read: Vec<(Piece<T>, PieceRead)> = Vec::new();
    let mut spent = 0;
    while let Some(piece) = queue.pop_front() {
        spent += 1;
        let (mut got, _) = geom_core::k_stats::detached(|| classify(&piece, arms, faces, band));
        if matches!(got, PieceRead::Undecided(_)) {
            let closing = ends(&piece).into_iter().flatten().find_map(|end| {
                geom_core::k_stats::detached(|| end_read(&piece, end, arms, faces, band))
                    .0
                    .map(|read| PieceRead::Closing(end, read))
            });
            got = closing.unwrap_or(got);
        }
        match got {
            PieceRead::Undecided(_) if piece.depth < DEPTH && spent + queue.len() < READS => {
                queue.extend(piece.halves());
            }
            got => read.push((piece, got)),
        }
    }
    read.sort_by_key(|(p, _)| p.key());
    settle_open(&mut read, band);
    // A piece's decisions recorded in the caller's frame (`record`), a
    // touch's by the factor found aside to decide it.
    let take = |p: &Piece<T>, got: PieceRead| {
        let touched = matches!(got, PieceRead::Touching).then(|| {
            let norms = norm_bounds(p);
            factors(p, arms, faces).iter().position(|f| {
                matches!(
                    geom_core::k_stats::detached(|| factor_touch(f, norms, band)).0,
                    Ok(geom_core::k_stats::Magnitude::Zero)
                )
            })
        });
        record(p, got, touched.flatten(), arms, faces, band);
    };
    let decided: Vec<usize> = (0..read.len())
        .filter(|&k| !matches!(read[k].1, PieceRead::Undecided(_)))
        .collect();
    // Crossings of opposite sign on two pieces that abut meet at a jump
    // of the sine (`Contact::Crossings`), never at a touch.
    let jump = |a: usize, b: usize| {
        read[a].1.crossing().is_some()
            && read[b].1.crossing().is_some()
            && read[a].0.end_key() == read[b].0.key()
    };
    if let Some(w) = decided
        .windows(2)
        .find(|w| !read[w[0]].1.same(read[w[1]].1) && !jump(w[0], w[1]))
    {
        let (a, b) = (&read[w[0]].0, &read[w[1]].0);
        take(a, read[w[0]].1);
        take(b, read[w[1]].1);
        let sign = read[w[0]].1.crossing().is_some() && read[w[1]].1.crossing().is_some();
        return Ok(Contact::Mixed {
            from: a.end(),
            to: b.start(),
            params: (a.param(a.num + 1), b.param(b.num)),
            sign,
        });
    }
    if let Some(&(ref piece, got)) = read
        .iter()
        .find(|(_, r)| matches!(r, PieceRead::Undecided(_)))
    {
        take(piece, got);
        let PieceRead::Undecided(cause) = got else {
            unreachable!("the piece found is undecided")
        };
        return Err(cause);
    }
    let Some((_, verdict)) = read.first() else {
        return Err(crate::dihedral_side::unread(CONTACT_TOUCH, band));
    };
    // The verdict's closest call: the least crossing, or the greatest
    // touch. Each piece was decided at its own arms, so recording it
    // re-takes a decision already made.
    let closest = |key: &dyn Fn(&Piece<T>, PieceRead) -> Option<T>, least: bool| {
        read.iter()
            .filter_map(|(p, got)| key(p, *got).map(|k| (p, *got, k)))
            .reduce(|a, b| {
                // Ties keep the earlier piece.
                let kept = if least { a.2.min(b.2) } else { a.2.max(b.2) };
                if kept.same_value(a.2) { a } else { b }
            })
    };
    if let Some(sign) = verdict.crossing() {
        let least = closest(
            &|p, got| match got {
                PieceRead::Crossing(s) => Some(crossing_margin(p, s, arms, faces)),
                _ => None,
            },
            true,
        );
        if let Some((p, got, _)) = least {
            take(p, got);
        }
        for (p, got) in &read {
            if let PieceRead::Closing(..) = got {
                take(p, *got);
            }
        }
        let first_jump = (1..read.len()).find(|&k| !read[k - 1].1.same(read[k].1));
        return Ok(match first_jump {
            Some(k) => Contact::Crossings {
                at: read[k].0.start(),
            },
            None => {
                let at = |end: End| {
                    read.iter().find_map(|(_, got)| match *got {
                        PieceRead::Closing(e, EndRead { order, .. }) if e == end => order,
                        _ => None,
                    })
                };
                // Kept of a cover between analytic faces alone, the only
                // ones whose closes a reader asks.
                let closes = faces.map(|_| CreaseCloses {
                    start: at(End::Start),
                    end: at(End::Finish),
                });
                Contact::Crossing(Crossed { sign, closes })
            }
        });
    }
    match *verdict {
        PieceRead::Touching => {
            let most = closest(&|p, _| Some(sine_bounds(p).2), false);
            if let Some((p, got, _)) = most {
                take(p, got);
            }
            Ok(Contact::Touching)
        }
        PieceRead::Undecided(cause) => Err(cause),
        PieceRead::Crossing(_) | PieceRead::Closing(..) => {
            unreachable!("a crossing is read above")
        }
    }
}

// ---------------------------------------------------------------------
// Two analytic faces along a line or a conic
// ---------------------------------------------------------------------

/// **The carrier over one piece, homogeneous**: its point `x / q` and its
/// derivative `d / q` in the piece's own parameter, each over the
/// piece's `[0, 1]`.
struct Homogeneous<T> {
    x: BVec<T>,
    q: Bern<T>,
    d: BVec<T>,
}

/// A line's span, whole: `x` its points from `t0` to `t1`, `q = 1`, `d` its
/// derivative, along the carrier's own direction whichever way the span
/// runs, as a conic's is.
fn line_piece<T: Decide>(carrier: &Curve3<T>, (t0, t1): (T, T)) -> Homogeneous<T> {
    let (p0, p1) = (carrier.eval(t0), carrier.eval(t1));
    Homogeneous {
        x: [
            Bern::line(p0.x, p1.x),
            Bern::line(p0.y, p1.y),
            Bern::line(p0.z, p1.z),
        ],
        q: Bern::constant(T::one()),
        d: bvec_const(carrier.deriv(t0)),
    }
}

/// A conic over `[a, b]`, about its middle `c` in the half-angle
/// `s = tan((θ − c)/2) ∈ [−τ, τ]`: with `P`, `P′`, `P″` the point and its
/// derivatives at `c`, `P(θ) = P + P′·sin φ + P″·(1 − cos φ)`, so
/// `x = P·(1 + s²) + 2P′·s + 2P″·s²`, `q = 1 + s²` and
/// `d = 2P″·s + P′·(1 − s²)`.
fn conic_piece<T: Decide>(
    conic: &dyn geom::Conic<T>,
    (a, b): (T, T),
) -> (Homogeneous<T>, ParamMap<T>) {
    let two = T::integer(2_u32);
    let c = (a + b) / two;
    let tau = ((b - a) / T::integer(4_u32)).tan();
    let (p, p1, p2) = (
        conic.point_at(c),
        conic.derivative_at(c),
        conic.second_derivative_at(c),
    );
    let s = Bern::line(-tau, tau);
    let s2 = s
        .times(&s)
        .unwrap_or_else(|| unreachable!("a line's square is of degree two"));
    let one = Bern::constant(T::one());
    let q = one.plus(&s2);
    let origin = Vec3::new(p.x, p.y, p.z);
    let x = bvec_plus(
        &bvec_plus(&bvec_along(origin, &q), &bvec_along(p1, &s.scaled(two))),
        &bvec_along(p2, &s2.scaled(two)),
    );
    let d = bvec_plus(
        &bvec_along(p2, &s.scaled(two)),
        &bvec_along(p1, &one.minus(&s2)),
    );
    (Homogeneous { x, q, d }, ParamMap::HalfAngle(c, tau))
}

/// **A face's polynomial gradient along the carrier**, its numerator over
/// a power of `q`: a multiple of the face's implicit gradient
/// ([`crate::implicit::implicit_gradient`]) at every point of the face
/// where that is defined, so it reads the same normal as the stations.
/// A plane's normal; `p − c` on a sphere; the radial part `w` on a
/// cylinder; `cos²α·w − sin²α·h·a` on a cone (`h` the height over the
/// apex along the axis `a`), `ρ·cos α` times its unit normal; and on a
/// torus or a spindle `∇F = 4(|p − c|² + R² − r²)(p − c) − 8R²·w`, `8ρRr`
/// times its unit normal, `R` signed (negative on a lemon). `None` for a
/// face with no implicit form. [`Field`] says which multiple a face reads.
fn gradient<T: Decide>(surface: &Surface<T>, h: &Homogeneous<T>) -> Option<BVec<T>> {
    let rel = |o: geom_core::Point3<T>| {
        let o = Vec3::new(o.x, o.y, o.z);
        bvec_minus(&h.x, &bvec_along(o, &h.q))
    };
    let radial = |q: &BVec<T>, axis: Vec3<T>| {
        let height = bvec_dot_const(q, axis);
        (bvec_minus(q, &bvec_along(axis, &height)), height)
    };
    Some(match *surface {
        Surface::Plane { frame, .. } => bvec_const(frame.axis()),
        Surface::Sphere { frame, .. } => rel(frame.origin()),
        Surface::Cylinder { frame, .. } => radial(&rel(frame.origin()), frame.axis()).0,
        Surface::Cone {
            frame, half_angle, ..
        } => {
            let (s_a, c_a) = half_angle.sin_cos();
            let axis = frame.axis();
            let (w, height) = radial(&rel(frame.origin()), axis);
            bvec_minus(
                &w.map(|c| c.scaled(c_a.powi(2))),
                &bvec_along(axis, &height.scaled(s_a.powi(2))),
            )
        }
        Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
            let (major, minor) = surface.revolved_radii();
            let axis = frame.axis();
            let q = rel(frame.origin());
            let (w, _) = radial(&q, axis);
            let qq = h.q.times(&h.q)?;
            let k = bvec_dot(&q, &q)?.plus(&qq.scaled(major.powi(2) - minor.powi(2)));
            bvec_minus(
                &bvec_times(&q, &k.scaled(T::integer(4_u32)))?,
                &bvec_times(&w, &qq.scaled(T::integer(8_u32) * major.powi(2)))?,
            )
        }
        Surface::Nurbs(_) | Surface::Approx(_) => return None,
    })
}

/// **Which normal field a face reads along an edge**: a polynomial field,
/// a positive multiple of the face's unit normal, nonzero over the closed
/// edge where the face has a normal there.
#[derive(Clone, Copy, Debug)]
enum Field<T: Real> {
    /// The face's [`gradient`].
    Gradient,
    /// Its negation: a lemon's `∇F`, `8ρRr` times the normal with `R < 0`.
    Negated,
    /// A spindle along one of its meridians: the meridian sphere's
    /// gradient `p − c`, `c` the meridian circle's centre, `r` times the
    /// normal there, which `∇F` is too but for its factor `ρ`, zero at the
    /// poles the meridian reaches.
    Meridian(geom_core::Point3<T>),
}

/// **The field a face reads along `carrier`** ([`Field`]). A spindle's
/// carrier is its meridian where the carrier is a circle whose plane holds
/// the axis, whose centre lies off the centre square to the axis by `|R|`,
/// and whose radius is `r`, each decided within the band
/// (`"contact_meridian"`, one decision on the greatest of the four
/// departures); one decided off it reads `∇F`, signed, whatever the
/// others read.
///
/// # Errors
///
/// The escalation where no quantity is decided off zero and one is not
/// decided within the band.
fn field<T: Decide>(
    surface: &Surface<T>,
    carrier: &Curve3<T>,
    band: Band,
) -> Result<Field<T>, Indeterminate> {
    let Surface::Spindle { frame, sheet } = surface else {
        return Ok(Field::Gradient);
    };
    let signed = match sheet.side() {
        geom::SheetSide::Lemon => Field::Negated,
        _ => Field::Gradient,
    };
    let Curve3::Circle(circle) = carrier else {
        return Ok(signed);
    };
    // The circle's centre, read off its points: `P + P″` at any angle.
    let zero_angle = T::zero();
    let centre = geom::Conic::point_at(circle, zero_angle)
        + geom::Conic::second_derivative_at(circle, zero_angle);
    let axis = frame.axis();
    let off = centre - frame.origin();
    let (major, minor) = (sheet.major_magnitude().get(), sheet.minor_radius());
    // The four quantities, each a length, read as one magnitude: the
    // greatest of their distances from zero. It is decided off zero
    // wherever any one of them is, so a quantity decided off zero settles
    // the field whatever the others read; it is Zero only where every one
    // is, and undecided only where none is decided off zero.
    let departure = [
        circle.axis().dot(axis) * minor,
        off.dot(axis),
        off.norm() - major,
        circle.radius() - minor,
    ]
    .into_iter()
    .fold(T::zero(), |m, x| m.max(x.abs()));
    match crate::dihedral::decide_magnitude(CONTACT_MERIDIAN, Margin::of(departure), band)? {
        geom_core::k_stats::Magnitude::Zero => Ok(Field::Meridian(centre)),
        geom_core::k_stats::Magnitude::Positive => Ok(signed),
    }
}

/// **A face's gradient along a piece**, [`gradient`]'s but for a cone
/// along a line. A line on a cone is a ruling, along which the cone's
/// normal holds still on each side of the apex and flips across it, and
/// its polynomial gradient, `ρ·cos α` times the unit normal, is linear in
/// the parameter and vanishes at the apex. The cone's normal there is held
/// as the sum of the gradients at the line's two ends, each a
/// non-negative multiple of it unless the apex lies inside the piece: the
/// ends' heights along the axis from the apex (`"contact_ruling_apex"`)
/// decided of one sign, or one of them zero, the end at the apex. The
/// sum is as long as the longer of the two, the end farther from the
/// apex. The piece has no gradient (`Ok(None)`) where they are of
/// opposite signs or both zero. The polynomial gradient's vanishing at an
/// end the edge reaches would otherwise leave no piece touching that end
/// a bound away from zero.
///
/// # Errors
///
/// The escalation of an end's side not decided. No side decided alone
/// settles the piece: against either side's reading, the other's three
/// leave both a gradient and none, so either side undecided leaves the
/// piece undecided, in whichever order they are read.
fn along<T: Decide>(
    surface: &Surface<T>,
    field: Field<T>,
    h: &Homogeneous<T>,
    band: Band,
) -> Result<Option<NormalAlong<T>>, Indeterminate> {
    let plain = |gradient| NormalAlong {
        gradient,
        ruling: None,
    };
    let Some(g) = (match field {
        Field::Gradient => gradient(surface, h),
        Field::Negated => {
            return Ok(gradient(surface, h).map(|g| plain(g.map(|c| c.scaled(-T::one())))));
        }
        Field::Meridian(c) => {
            let c = Vec3::new(c.x, c.y, c.z);
            return Ok(Some(plain(bvec_minus(&h.x, &bvec_along(c, &h.q)))));
        }
    }) else {
        return Ok(None);
    };
    let (Surface::Cone { frame, .. }, [_]) = (surface, h.q.0.as_slice()) else {
        return Ok(Some(plain(g)));
    };
    let last = h.x[0].0.len() - 1;
    let (apex, axis) = (frame.origin(), frame.axis());
    // The side of the apex plane each end of the line keeps.
    let side = |k: usize| -> Result<Sign, Indeterminate> {
        let p = geom_core::Point3::new(h.x[0].0[k], h.x[1].0[k], h.x[2].0[k]);
        let decided =
            crate::dihedral::decide_reported(CONTACT_APEX, Margin::of((p - apex).dot(axis)), band)?;
        Ok(decided.sign)
    };
    let apex = match (side(0)?, side(last)?) {
        (Sign::Zero, Sign::Zero) => return Ok(None),
        (Sign::Zero, _) => Some(End::Start),
        (_, Sign::Zero) => Some(End::Finish),
        (a, b) if a == b => None,
        _ => return Ok(None),
    };
    let end = |k: usize| Vec3::new(g[0].0[k], g[1].0[k], g[2].0[k]);
    Ok(Some(NormalAlong {
        gradient: bvec_const(end(0) + end(last)),
        ruling: Some(ruling(surface, h, apex)),
    }))
}

/// **A face's normal field along a piece** ([`along`]), with a cone's arm
/// along the ruling the piece lies on.
struct NormalAlong<T> {
    gradient: BVec<T>,
    ruling: Option<Ruling<T>>,
}

/// The piece's sine from the two gradients' numerators and the carrier's
/// derivative's: `w = (G₊ × G₋)·d`, over `|G₊|·|G₋|·|d|`; the powers of
/// `q` cancel. On a line, each cone's arm along the ruling ([`Ruling`]).
///
/// # Errors
///
/// [`along`]'s.
fn gradient_piece<T: Decide>(
    origin: u32,
    map: ParamMap<T>,
    [(plus, f1), (minus, f2)]: [(&Surface<T>, Field<T>); 2],
    h: &Homogeneous<T>,
    band: Band,
) -> Result<Option<Piece<T>>, Indeterminate> {
    let (Some(a1), Some(a2)) = (along(plus, f1, h, band)?, along(minus, f2, h, band)?) else {
        return Ok(None);
    };
    let (g1, g2) = (&a1.gradient, &a2.gradient);
    let formed = || -> Option<Piece<T>> {
        let sine = bvec_dot(&bvec_cross(g1, g2)?, &h.d)?;
        let down = vec![bvec_dot(g1, g1)?, bvec_dot(g2, g2)?, bvec_dot(&h.d, &h.d)?];
        let mut piece = Piece::first(origin, map, sine, (Vec::new(), down));
        piece.rulings = [&a1, &a2]
            .into_iter()
            .filter_map(|a| a.ruling.clone())
            .collect();
        Some(piece)
    };
    Ok(formed())
}

/// **A cone's arm along the line `h`**, a ruling ([`along`]), with the
/// end of it at the apex, if one is: its parallel radius is affine along
/// the ruling, zero at the apex, so over the line it is the line between
/// its values at the two ends. Held over the greater of the two, with
/// that end's arm ([`crate::curvature_arm::curvature_lever_arm`], D1's
/// own).
fn ruling<T: Decide>(cone: &Surface<T>, h: &Homogeneous<T>, apex: Option<End>) -> Ruling<T> {
    let last = h.x[0].0.len() - 1;
    let end = |k: usize| geom_core::Point3::new(h.x[0].0[k], h.x[1].0[k], h.x[2].0[k]);
    let (a, b) = (end(0), end(last));
    let (ra, rb) = (
        crate::curvature_arm::principal_radius(cone, a),
        crate::curvature_arm::principal_radius(cone, b),
    );
    let far = ra.max(rb);
    let at = if far.same_value(ra) { a } else { b };
    Ruling {
        scale: Bern::line(ra / far, rb / far),
        arm: crate::curvature_arm::curvature_lever_arm(cone, at),
        apex,
    }
}

/// **The cover of two analytic faces along a line or a conic carrier**
/// over `(t0, t1)` (module docs): a line's span whole, a conic's in
/// [`CONIC_PIECES`] equal cuts of its angle (a span of at most a turn).
/// `None` where a face has no polynomial gradient or the carrier is
/// neither; an error where a face's field ([`field`]) or a cone's side of
/// its apex ([`along`]) is not decided.
pub(crate) fn conic_first_cut<T: Decide>(
    faces: [&Surface<T>; 2],
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Option<Result<Vec<Piece<T>>, Indeterminate>> {
    let read = || -> Result<Option<Vec<Piece<T>>>, Indeterminate> {
        let [plus, minus] = faces;
        let faces = [
            (plus, field(plus, carrier, band)?),
            (minus, field(minus, carrier, band)?),
        ];
        if let Curve3::Line(_) = carrier {
            let h = line_piece(carrier, (t0, t1));
            let piece = gradient_piece(0, ParamMap::Affine(t0, t1), faces, &h, band)?;
            return Ok(piece.map(|p| vec![p]));
        }
        let Some(conic) = carrier.conic() else {
            return Ok(None);
        };
        let n = T::integer(CONIC_PIECES);
        let pieces = (0..CONIC_PIECES)
            .map(|j| {
                let at = |k: u32| t0 + (t1 - t0) * (T::integer(k) / n);
                let (h, map) = conic_piece(conic, (at(j), at(j + 1)));
                gradient_piece(j, map, faces, &h, band)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(pieces.into_iter().collect())
    };
    read().transpose()
}

/// **Whether the identity means reaches two analytic faces along
/// `carrier`**: both faces have a polynomial gradient and the carrier is
/// a line or a conic.
pub(crate) fn conic_reaches<T: Real>(faces: [&Surface<T>; 2], carrier: &Curve3<T>) -> bool {
    let analytic = |s: &Surface<T>| {
        matches!(
            s,
            Surface::Plane { .. }
                | Surface::Sphere { .. }
                | Surface::Cylinder { .. }
                | Surface::Cone { .. }
                | Surface::Torus { .. }
                | Surface::Spindle { .. }
        )
    };
    analytic(faces[0])
        && analytic(faces[1])
        && matches!(
            carrier,
            Curve3::Line(_) | Curve3::Circle(_) | Curve3::Ellipse(_)
        )
}

/// **How far `carrier` keeps from a cone's axis over `(t0, t1)`**, from
/// below and from above: the carrier's distance from the axis through
/// `apex` along the unit `axis`, bounded on the carrier's own pieces (a
/// line's span whole, a conic's [`CONIC_PIECES`] cuts) by the hulls of
/// its square's numerator and denominator. `None` for a carrier that is
/// neither a line nor a conic.
pub(crate) fn parallel_radii_along<T: Decide>(
    (apex, axis): (geom_core::Point3<T>, Vec3<T>),
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
) -> Option<(T, T)> {
    let pieces: Vec<Homogeneous<T>> = if let Curve3::Line(_) = carrier {
        vec![line_piece(carrier, (t0, t1))]
    } else {
        let conic = carrier.conic()?;
        let n = T::integer(CONIC_PIECES);
        let at = |k: u32| t0 + (t1 - t0) * (T::integer(k) / n);
        (0..CONIC_PIECES)
            .map(|j| conic_piece(conic, (at(j), at(j + 1))).0)
            .collect()
    };
    let apex = Vec3::new(apex.x, apex.y, apex.z);
    let zero = T::zero();
    pieces
        .iter()
        .map(|h| {
            let rel = bvec_minus(&h.x, &bvec_along(apex, &h.q));
            let off = bvec_minus(&rel, &bvec_along(axis, &bvec_dot_const(&rel, axis)));
            let (num_lo, num_hi) = bvec_dot(&off, &off)?.hull();
            let (q_lo, q_hi) = h.q.times(&h.q)?.hull();
            Some(((num_lo.max(zero) / q_hi).sqrt(), (num_hi / q_lo).sqrt()))
        })
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .reduce(|(lo, hi), (l, h)| (lo.min(l), hi.max(h)))
}

// ---------------------------------------------------------------------
// A row of both faces' spline charts
// ---------------------------------------------------------------------

/// **An edge at one of its points, as the row of a spline chart its image
/// runs along**: what puts the edge's own curve in the place of the
/// chart's copy of it (module docs), to the second order.
#[derive(Clone, Copy, Debug)]
pub struct EdgeOnRow<T: Real> {
    /// Whether the row runs along the chart's `u`, else along its `v`.
    along_u: bool,
    /// The edge's derivatives there, `C′` and `C″`.
    ders: [Vec3<T>; 2],
    /// The row's parameter's rate along the edge's, where the image states
    /// it as one number; an arc rim's is read off the chart.
    rate: Option<T>,
}

impl<T: Decide> EdgeOnRow<T> {
    /// `carrier` at `t` along `image`; `None` where the image is no iso
    /// row of a chart.
    #[must_use]
    pub fn at(image: &crate::Pcurve<T>, carrier: &Curve3<T>, t: T) -> Option<Self> {
        let (along_u, _) = crate::description::row_of(image)?;
        let rate = match *image {
            crate::Pcurve::IsoLine { rate, .. } => Some(rate),
            _ => None,
        };
        Some(Self {
            along_u,
            ders: [carrier.deriv(t), carrier.deriv2(t)],
            rate,
        })
    }

    /// **The jet of the wall that holds the edge exactly**, off the stored
    /// wall's `jet` on the row: `S + δ·b`, with `b′ = b″ = 0` at the edge,
    /// has the edge's own derivatives along it and every other of `S`'s.
    /// Along an arc rim the second derivative is the edge's up to a
    /// multiple of the first, which no curvature reads.
    pub(crate) fn held(&self, jet: &geom::SurfaceJet<T>) -> geom::SurfaceJet<T> {
        let [first, second] = self.ders;
        let along = if self.along_u { jet.du } else { jet.dv };
        let per = self.rate.map_or_else(
            || along.dot(first) / first.dot(first),
            |rate| T::one() / rate,
        );
        let (first, second) = (first * per, second * per.powi(2));
        if self.along_u {
            geom::SurfaceJet {
                du: first,
                duu: second,
                ..*jet
            }
        } else {
            geom::SurfaceJet {
                dv: first,
                dvv: second,
                ..*jet
            }
        }
    }
}

/// **A wall's row, run along the edge**: its chart posed so the row is
/// its `v`-start and its `u` increases with the edge's parameter
/// `t = (u − at0) / rate`, with how the posed chart's normal relates to
/// the face's own (`flips`, each pose negating it).
struct PosedRow<T: Real> {
    chart: geom::NurbsSurface<T>,
    flips: bool,
    at0: T,
    rate: T,
    /// The direction `D` the wall leaves the edge in, over each of the
    /// row's knot spans: the chart's derivative across the row, its
    /// numerator over the row's weight squared. How the row itself runs is
    /// not kept, since it is never read as the edge's (module docs).
    leaves: Vec<BVec<T>>,
}

impl<T: Decide> PosedRow<T> {
    /// `chart` along `image`, or `None` where the image is no iso line
    /// along a domain side of it, or a product is past the degree it is
    /// exact at.
    ///
    /// # Errors
    ///
    /// Which way the image runs along the row, in band
    /// ([`CONTACT_ROW_WAY`]), read as the length the edge runs along it.
    fn of(
        chart: &geom::NurbsSurface<T>,
        image: &crate::Pcurve<T>,
        (t0, t1): (T, T),
        band: Band,
    ) -> Option<Result<Self, Indeterminate>> {
        use crate::ssi::{ChartAxis, ChartEnd};
        let crate::Pcurve::IsoLine { at0, rate, .. } = *image else {
            return None;
        };
        let side = crate::description::domain_side(chart, image)?;
        let (chart, transposed) = match side.fixed {
            ChartAxis::V => (chart.clone(), false),
            ChartAxis::U => (chart.transposed(), true),
        };
        let (chart, reversed) = match side.end {
            ChartEnd::Low => (chart, false),
            ChartEnd::High => (chart.reversed_v(), true),
        };
        let speeds = row_speeds(&chart)?;
        let breaks: Vec<T> = chart.knot_values_u().breakpoints().collect();
        let run = run_between(&breaks, &speeds, (at0 + rate * t0, at0 + rate * t1));
        let way = match crate::dihedral::decide_nonzero(CONTACT_ROW_WAY, Margin::of(run), band) {
            Ok(way) => way,
            Err(cause) => return Some(Err(cause)),
        };
        let (chart, backwards) = match way {
            NonzeroSign::Positive => (chart, false),
            NonzeroSign::Negative => (chart.reversed_u(), true),
        };
        let zero = T::zero();
        let (at0, rate) = if backwards {
            (zero - at0, zero - rate)
        } else {
            (at0, rate)
        };
        let knots = chart.knot_values_u();
        let on = homogeneous_spans(knots, &net_row(&chart, 0))?;
        let next = homogeneous_spans(knots, &net_row(&chart, 1))?;
        let leaves = on
            .iter()
            .zip(&next)
            .map(|((a0, w0), (a1, w1))| {
                Some(bvec_minus(&bvec_times(a1, w0)?, &bvec_times(a0, w1)?))
            })
            .collect::<Option<_>>()?;
        Some(Ok(Self {
            flips: (transposed != reversed) != backwards,
            chart,
            at0,
            rate,
            leaves,
        }))
    }

    /// The row's breakpoints on the edge's parameter, increasing.
    fn breaks(&self) -> Vec<T> {
        self.chart
            .knot_values_u()
            .breakpoints()
            .map(|u| (u - self.at0) / self.rate)
            .collect()
    }
}

/// The homogeneous control points `(w·P, w)` of net row `j` (`v` index)
/// of `chart`, along `u`.
fn net_row<T: Real>(chart: &geom::NurbsSurface<T>, j: usize) -> Vec<[T; 4]> {
    let (nu, nv) = chart.control_counts();
    let (control, weights) = (chart.control(), chart.weights());
    (0..nu)
        .map(|i| homogeneous(control[i * nv + j], weights[i * nv + j]))
        .collect()
}

fn homogeneous<T: Real>(p: geom_core::Point3<T>, w: T) -> [T; 4] {
    [p.x * w, p.y * w, p.z * w, w]
}

/// A spline curve's homogeneous point and weight on one knot span.
type HomogeneousSpan<T> = (BVec<T>, Bern<T>);

/// **A spline curve's homogeneous point and weight in Bernstein form on
/// each nonempty knot span**, by the blossom
/// ([`geom_core::spline::pieces::span_row`]). `None` where a span's row
/// is not formed.
fn homogeneous_spans<T: Decide>(
    knots: &geom_core::spline::Knots<T>,
    net: &[[T; 4]],
) -> Option<Vec<HomogeneousSpan<T>>> {
    let (p, values) = (knots.degree(), knots.values());
    let runs: Vec<(T, usize)> = knots.runs().collect();
    runs[..runs.len() - 1]
        .iter()
        .scan(0, |last, &(_, multiplicity)| {
            *last += multiplicity;
            Some(*last - 1)
        })
        .map(|k| {
            let channel = |c: usize| {
                let active: Vec<T> = net[k - p..=k].iter().map(|q| q[c]).collect();
                let ends = (values[k], values[k + 1]);
                geom_core::spline::pieces::span_row(&active, values, k - p, ends).map(Bern)
            };
            Some(([channel(0)?, channel(1)?, channel(2)?], channel(3)?))
        })
        .collect()
}

/// The `v`-start row of `chart`'s greatest speed over each of its nonempty
/// knot spans, in ascending order, in metres per unit of `u`
/// ([`geom::NurbsCurve3::span_speed_upper_bounds`]). `None` where the row's
/// degree is past that bound's.
fn row_speeds<T: Decide>(chart: &geom::NurbsSurface<T>) -> Option<Vec<T>> {
    let (_, nv) = chart.control_counts();
    let row = geom::NurbsCurve3::new(
        chart.knot_values_u().clone(),
        chart.control().iter().step_by(nv).copied().collect(),
        chart.weights().iter().step_by(nv).copied().collect(),
    )
    .ok()?;
    span_speeds(&row)
}

fn span_speeds<T: Decide>(curve: &geom::NurbsCurve3<T>) -> Option<Vec<T>> {
    let spans = curve.span_speed_upper_bounds()?;
    Some(spans.into_iter().map(|(_, speed)| speed).collect())
}

/// **How long a curve runs from `from` to `to`, from above** and signed by
/// the way it runs: the part of each span between them, `breaks` its
/// breakpoints, times its greatest speed there (`speeds`). Past its ends a
/// curve is measured at its end spans' speeds.
fn run_between<T: Real>(breaks: &[T], speeds: &[T], (from, to): (T, T)) -> T {
    let last = speeds.len() - 1;
    speeds
        .iter()
        .enumerate()
        .map(|(j, &speed)| {
            let within = |t: T| {
                let t = if j == 0 { t } else { t.max(breaks[j]) };
                if j == last { t } else { t.min(breaks[j + 1]) }
            };
            (within(to) - within(from)) * speed
        })
        .fold(T::zero(), |run, part| run + part)
}

/// The numerator of a homogeneous curve's derivative over its weight
/// squared.
fn row_derivative<T: Real>(a: &BVec<T>, w: &Bern<T>) -> Option<BVec<T>> {
    Some(bvec_minus(
        &bvec_times(&a.clone().map(|c| c.derivative()), w)?,
        &bvec_times(a, &w.derivative())?,
    ))
}

/// **The edge's own curve**, as a row is read along it: its breakpoints
/// on its parameter, its greatest speed between each two of them, and there
/// its homogeneous point and its derivative's numerator.
struct EdgeSpans<T> {
    breaks: Vec<T>,
    speeds: Vec<T>,
    spans: Vec<EdgeSpan<T>>,
}

struct EdgeSpan<T> {
    point: HomogeneousSpan<T>,
    tangent: BVec<T>,
}

impl<T: Decide> EdgeSpans<T> {
    /// Where the length of the edge from `from` to `to`, signed, lies
    /// against the band ([`CONTACT_ROW_SPAN`]).
    fn place(&self, from: T, to: T, band: Band) -> Result<geom_core::Sign, Indeterminate> {
        let run = run_between(&self.breaks, &self.speeds, (from, to));
        crate::dihedral::decide(CONTACT_ROW_SPAN, Margin::of(run), band)
    }

    /// `carrier` over the edge `(t0, t1)`: a line over the edge alone, a
    /// spline on its own knot spans. `None` for a carrier of another kind,
    /// along which no chart's iso line runs at a constant rate.
    fn of(carrier: &Curve3<T>, (t0, t1): (T, T)) -> Option<Self> {
        match carrier {
            Curve3::Line(line) => {
                let (a, b) = (carrier.eval(t0), carrier.eval(t1));
                let point = [
                    Bern::line(a.x, b.x),
                    Bern::line(a.y, b.y),
                    Bern::line(a.z, b.z),
                ];
                let dir = line.dir.get();
                Some(Self {
                    breaks: vec![t0, t1],
                    speeds: vec![T::one()],
                    spans: vec![EdgeSpan {
                        point: (point, Bern::constant(T::one())),
                        tangent: bvec_const(dir),
                    }],
                })
            }
            Curve3::Nurbs(curve) => Self::of_spline(curve),
            _ => None,
        }
    }

    /// A spline's own polynomials, one on each of its knot spans.
    fn of_spline(curve: &geom::NurbsCurve3<T>) -> Option<Self> {
        let knots = curve.knot_values();
        let net: Vec<[T; 4]> = curve
            .control()
            .iter()
            .zip(curve.weights())
            .map(|(&p, &w)| homogeneous(p, w))
            .collect();
        let spans = homogeneous_spans(knots, &net)?
            .into_iter()
            .map(|point| {
                let tangent = row_derivative(&point.0, &point.1)?;
                Some(EdgeSpan { point, tangent })
            })
            .collect::<Option<_>>()?;
        Some(Self {
            breaks: knots.breakpoints().collect(),
            speeds: span_speeds(curve)?,
            spans,
        })
    }
}

/// **A cut of the edge**: where it lies on the edge's parameter, from `t`
/// to `upto`; for each curve, the first and the last of its breakpoints
/// there; and whether they are one place (`open` where they are not
/// decided to be, or lie so that no one breakpoint of each is the others').
#[derive(Clone)]
struct Cut<T> {
    t: T,
    upto: T,
    open: bool,
    of: Vec<Option<(usize, usize)>>,
}

/// **The breakpoints of every curve read along the edge** (`curves`, each
/// its breakpoints on the edge's parameter, increasing), **gathered where
/// they lie together**: two that are not decided to lie apart are in one
/// cut, and so is any that lies among them. Which curve is read first
/// decides nothing here: the breakpoints are taken together, in the order
/// their values' middles fall in, and two whose order a box leaves open are
/// in one cut whichever way round they are taken.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the length between two breakpoints, spliced where it is decided and superseded where it is not, since every pairing of the pieces beside them is then read in its place"
)]
fn gathered<T: Decide>(edge: &EdgeSpans<T>, curves: &[Vec<T>], band: Band) -> Vec<Cut<T>> {
    use geom_core::Sign;
    use geom_core::k_stats::{detached, splice, splice_superseded};
    let place = |from: T, to: T| {
        let (placed, log) = detached(|| edge.place(from, to, band));
        match placed {
            Ok(_) => splice(log),
            Err(_) => splice_superseded(log),
        }
        placed.ok()
    };
    let mut every: Vec<(f64, usize, usize)> = curves
        .iter()
        .enumerate()
        .flat_map(|(k, breaks)| {
            let at = move |(j, t): (usize, &T)| (t.middle().unwrap_or(f64::NAN), k, j);
            breaks.iter().enumerate().map(at)
        })
        .collect();
    every.sort_by(|a, b| a.0.total_cmp(&b.0).then((a.1, a.2).cmp(&(b.1, b.2))));
    let mut cuts: Vec<Cut<T>> = Vec::with_capacity(every.len());
    for (_, k, j) in every {
        let t = curves[k][j];
        let mut cut = Cut {
            t,
            upto: t,
            open: false,
            of: vec![None; curves.len()],
        };
        cut.of[k] = Some((j, j));
        while let Some(last) = cuts.last() {
            let apart = place(last.upto, cut.t);
            if apart == Some(Sign::Positive) {
                break;
            }
            let last = cuts
                .pop()
                .unwrap_or_else(|| unreachable!("a last cut was read"));
            for (of, before) in cut.of.iter_mut().zip(last.of) {
                *of = match (before, *of) {
                    (Some((first, _)), Some((_, last))) => Some((first, last)),
                    (one, other) => one.or(other),
                };
            }
            cut.t = last.t.min(cut.t);
            cut.upto = last.upto.max(cut.upto);
            cut.open |= last.open || apart != Some(Sign::Zero);
        }
        cuts.push(cut);
    }
    // Breakpoints each within the band of the next can lie further apart
    // than the band end to end, and are one place only where they do not.
    for cut in &mut cuts {
        let several = cut.of.iter().flatten().map(|(a, b)| b - a + 1);
        cut.open |= several.sum::<usize>() > 2 && place(cut.t, cut.upto) != Some(Sign::Zero);
    }
    cuts
}

/// **The edge's cuts, at every breakpoint of every curve read along it.**
///
/// **Two curves' breakpoints are one cut where the edge between them is
/// decided within the band**, each curve read up to its own. That moves
/// one wall along the edge by less than the band, as the correction of its
/// copy moves it across (so by both a wall is moved by less than twice the
/// band), and a kink that both walls take there is one kink:
/// read in the order the breakpoints fall in, the stretch between them
/// pairs one wall before it with the other past it, a crease that is no
/// wider than the band.
///
/// **Two breakpoints of one curve are never one cut**, so no span of a
/// curve is passed over, however short. Where several of one curve lie
/// together within the band ([`gathered`]), each is one cut with the
/// other curves' of the same place in the run, counted from the run's
/// start, or from its end where the curves end there. Where the curves have
/// not as many each, no one breakpoint of one is another's, and the cut is
/// open ([`stretches`]).
fn cuts_along<T: Decide>(edge: &EdgeSpans<T>, curves: &[Vec<T>], band: Band) -> Vec<Cut<T>> {
    let mut cuts = Vec::new();
    for cut in gathered(edge, curves, band) {
        let held: Vec<(usize, usize, usize)> = cut
            .of
            .iter()
            .enumerate()
            .filter_map(|(k, of)| of.map(|(first, last)| (k, first, last)))
            .collect();
        let most = held.iter().map(|(_, a, b)| b - a + 1).max().unwrap_or(0);
        let ends = |&(k, _, last): &(usize, usize, usize)| last + 1 == curves[k].len();
        let level = |&(_, first, last): &(usize, usize, usize)| last - first + 1 == most;
        // Curves that start here line up by their starts, and curves that
        // end here by their ends; a curve that does neither has to have as
        // many breakpoints as any.
        let starting = held.iter().all(|h| h.1 == 0 || level(h));
        let ending = held.iter().all(|h| ends(h) || level(h));
        if cut.open || most == 1 || !(starting || ending) {
            let open = cut.open || most != 1;
            cuts.push(Cut { open, ..cut });
            continue;
        }
        for place in 0..most {
            let mut of = vec![None; curves.len()];
            let mut at: Option<T> = None;
            for &(k, first, last) in &held {
                let from = if starting {
                    0
                } else {
                    most - (last - first + 1)
                };
                let Some(j) = place.checked_sub(from).map(|n| first + n) else {
                    continue;
                };
                if j <= last {
                    of[k] = Some((j, j));
                    at = Some(at.map_or(curves[k][j], |at| at.min(curves[k][j])));
                }
            }
            let t = at.unwrap_or(cut.t);
            cuts.push(Cut {
                t,
                upto: t,
                open: false,
                of,
            });
        }
    }
    cuts
}

/// **One stretch of the edge between two cuts**, on which each curve read
/// along it keeps to one of its knot spans.
struct Stretch<T> {
    /// Its ends on the edge's parameter.
    ends: (T, T),
    /// For each curve, its knot span and where in it the stretch starts and
    /// ends, in the span's own `[0, 1]`, `None` at its own breakpoint.
    parts: Vec<(usize, [Option<T>; 2])>,
    /// Whether it is one pairing of the pieces beside an open cut, which
    /// says nothing by itself ([`Piece::open`]).
    open: bool,
}

impl<T: Decide> Stretch<T> {
    /// `form`, over curve `k`'s whole span, on the stretch.
    fn restrict(&self, k: usize, form: &Bern<T>) -> Bern<T> {
        let (_, [from, to]) = self.parts[k];
        if from.is_none() && to.is_none() {
            return form.clone();
        }
        form.over(from.unwrap_or_else(T::zero), to.unwrap_or_else(T::one))
    }

    fn restrict_vec(&self, k: usize, form: &BVec<T>) -> BVec<T> {
        core::array::from_fn(|c| self.restrict(k, &form[c]))
    }
}

/// **The stretches of the edge `(t0, t1)`** between the breakpoints of the
/// curves read along it, `edge` and then `rows`, in the edge's order.
///
/// The edge's two ends are cut at as breakpoints are: they are the ends of
/// a curve of one span, and a stretch that curve does not reach is off the
/// edge. So a breakpoint within the band of an end is one place with it,
/// and one whose length from it is in band is an open cut like any other.
/// Every stretch inside the edge is read, however short: a wall can turn
/// as far over a short one as over a long one.
///
/// An open cut is no one place: the stretches beside it stop at its first
/// breakpoint and start at its last, for every curve alike, and across it
/// every pairing of the spans its curves keep to there is read over all of
/// it ([`pairings`]), so whichever order the breakpoints fall in is among
/// them.
///
/// # Errors
///
/// Where an open cut has more pairings than are read
/// ([`CONTACT_ROW_PAIRINGS`]).
fn stretches<T: Decide>(
    edge: &EdgeSpans<T>,
    rows: &[&PosedRow<T>],
    (t0, t1): (T, T),
    band: Band,
) -> Result<Vec<Stretch<T>>, Indeterminate> {
    let curves: Vec<Vec<T>> = core::iter::once(edge.breaks.clone())
        .chain(rows.iter().map(|row| row.breaks()))
        .chain([vec![t0, t1]])
        .collect();
    let whole = curves.len() - 1;
    let along = |k: usize, j: usize, t: T| {
        let breaks = &curves[k];
        (t - breaks[j]) / (breaks[j + 1] - breaks[j])
    };
    // A curve's own breakpoint, where the cut is one place.
    let own = |cut: &Cut<T>, k: usize, j: usize| !cut.open && cut.of[k] == Some((j, j));
    let cuts = cuts_along(edge, &curves, band);
    // The span each curve keeps to past the cuts read so far: that of its
    // last breakpoint.
    let mut at: Vec<Option<usize>> = vec![None; curves.len()];
    let mut read = Vec::new();
    for (i, cut) in cuts.iter().enumerate() {
        let on_edge = at[whole] == Some(0) || cut.of[whole].is_some();
        if cut.open && on_edge {
            read.extend(
                pairings(cut, &curves, &at, &along)
                    .ok_or_else(|| crate::dihedral_side::unread(CONTACT_ROW_PAIRINGS, band))?,
            );
        }
        for ((at, of), breaks) in at.iter_mut().zip(&cut.of).zip(&curves) {
            if let Some((_, last)) = of {
                *at = (last + 1 < breaks.len()).then_some(*last);
            }
        }
        // A stretch the edge does not reach, or the last cut.
        let (Some(0), Some(next)) = (at[whole], cuts.get(i + 1)) else {
            continue;
        };
        let part = |(k, at): (usize, &Option<usize>)| {
            let j = (*at)?;
            let from = (!own(cut, k, j)).then(|| along(k, j, cut.upto));
            let to = (!own(next, k, j + 1)).then(|| along(k, j, next.t));
            Some((j, [from, to]))
        };
        // Every curve holds the edge whole, so it has a span on the edge.
        let parts: Option<Vec<_>> = at.iter().enumerate().map(part).collect();
        read.push(Stretch {
            ends: (cut.upto, next.t),
            parts: parts.ok_or_else(|| crate::dihedral_side::unread(CONTACT_ROW_SPAN, band))?,
            open: false,
        });
    }
    Ok(read)
}

/// The most pairings read across one open cut. Two walls and the edge, with
/// a breakpoint each, have six, and with two spans of each wall's there,
/// sixteen. Past this the cut is a run of many spans each about the band
/// long, whose pairings grow as the product of their numbers, and they are
/// not read.
const PAIRINGS: usize = 64;

/// **Every pairing, over the open `cut`, of the spans its curves keep to
/// there**, each from the span before its first breakpoint in the cut to
/// the one past its last, but the two that are all before or all past, which
/// the stretches beside the cut read. A curve with no breakpoint there keeps
/// to its span of `at`. `None` past [`PAIRINGS`], or where a curve has no
/// span there.
fn pairings<T: Decide>(
    cut: &Cut<T>,
    curves: &[Vec<T>],
    at: &[Option<usize>],
    along: &dyn Fn(usize, usize, T) -> T,
) -> Option<Vec<Stretch<T>>> {
    let ranges: Vec<(usize, usize)> = (0..curves.len())
        .map(|k| match cut.of[k] {
            Some((first, last)) => {
                let end = curves[k].len().checked_sub(2)?;
                Some((first.saturating_sub(1), last.min(end)))
            }
            None => at[k].map(|j| (j, j)),
        })
        .collect::<Option<_>>()?;
    let all = ranges
        .iter()
        .try_fold(1_usize, |all, (a, b)| all.checked_mul(b - a + 1))
        .filter(|&all| all <= PAIRINGS)?;
    let every = |reads: &dyn Fn(usize, (usize, usize)) -> bool| {
        (0..curves.len()).all(|k| cut.of[k].is_none_or(|of| reads(k, of)))
    };
    let before = every(&|_, (first, _)| first > 0);
    let past = every(&|k, (_, last)| last + 1 < curves[k].len());
    let read = (usize::from(before)..all - usize::from(past)).map(|mut pick| {
        let part = |(k, &(a, b)): (usize, &(usize, usize))| {
            let j = a + pick % (b - a + 1);
            pick /= b - a + 1;
            (j, [cut.t, cut.upto].map(|t| Some(along(k, j, t))))
        };
        Stretch {
            ends: (cut.t, cut.upto),
            parts: ranges.iter().enumerate().map(part).collect(),
            open: true,
        }
    });
    Some(read.collect())
}

/// **The cover of an edge that is a row of both faces' spline charts**
/// over its span `(t0, t1)` (module docs): on each stretch between the
/// breakpoints of the edge's curve and of the two rows ([`stretches`]),
/// `C′·(D₊ × D₋)` over `|C′ × D₊|·|C′ × D₋| / |C′|`, `C` the edge's own
/// curve and each `D` that wall's derivative across its row, at its own
/// image of the edge's parameter. The sine's sign is the posed charts'
/// turned back to the faces' own chart normals.
///
/// `None` where an image is no iso line along a domain side of its chart,
/// or the carrier is neither a line nor a spline.
///
/// # Errors
///
/// Which way an image runs along its row, or the place of a breakpoint,
/// in band.
pub(crate) fn net_cover<T: Decide>(
    [(plus, image_plus), (minus, image_minus)]: [Wall<'_, T>; 2],
    carrier: &Curve3<T>,
    span: (T, T),
    band: Band,
) -> Option<Result<Vec<Piece<T>>, Indeterminate>> {
    let (image_plus, image_minus) = (image_plus.pcurve(), image_minus.pcurve());
    // One chart on one side of its domain for both faces is a face against
    // itself across its own seam: each side's material lies past a
    // different end of the chart, which no one row's net holds.
    if core::ptr::eq(plus, minus)
        && crate::description::domain_side(plus, image_plus)
            == crate::description::domain_side(minus, image_minus)
    {
        return None;
    }
    let edge = EdgeSpans::of(carrier, span)?;
    let plus = PosedRow::of(plus, image_plus, span, band)?;
    let minus = PosedRow::of(minus, image_minus, span, band)?;
    let (plus, minus) = match (plus, minus) {
        (Ok(plus), Ok(minus)) => (plus, minus),
        (Err(cause), _) | (_, Err(cause)) => return Some(Err(cause)),
    };
    Some(net_pieces(&edge, &plus, Partner::Row(&minus), span, band))
}

/// **What a wall's row meets across the edge**: the other wall's row
/// (`Row`), or a plane (`Plane`, its normal, and whether it is the edge's
/// plus face).
enum Partner<'a, T: Real> {
    Row(&'a PosedRow<T>),
    Plane {
        normal: Vec3<T>,
        origin: Vec3<T>,
        plus: bool,
    },
}

/// **The cover of a spline wall's row against a plane** over the edge's
/// span `(t0, t1)`: on each stretch between the breakpoints of the edge's
/// curve and of the row, `(N × n)·C′` over `|N|·|C′|`, `N = C′ × D` the
/// wall's normal about the edge and `n` the plane's unit normal
/// (`normal`), the plus face's where `plane_plus`. A plane's normal is one
/// vector everywhere, so this is the dihedral's sine all along the edge,
/// which is decided within the band of the plane on each stretch
/// ([`CONTACT_ROW_ON_PLANE`]).
///
/// `None` as [`net_cover`].
///
/// # Errors
///
/// As [`net_cover`], and where a stretch of the edge is not decided on the
/// plane.
pub(crate) fn plane_cover<T: Decide>(
    (chart, image): Wall<'_, T>,
    (normal, origin): (Vec3<T>, geom_core::Point3<T>),
    plane_plus: bool,
    carrier: &Curve3<T>,
    span: (T, T),
    band: Band,
) -> Option<Result<Vec<Piece<T>>, Indeterminate>> {
    let edge = EdgeSpans::of(carrier, span)?;
    let row = match PosedRow::of(chart, image.pcurve(), span, band)? {
        Ok(row) => row,
        Err(cause) => return Some(Err(cause)),
    };
    let partner = Partner::Plane {
        normal,
        origin: Vec3::new(origin.x, origin.y, origin.z),
        plus: plane_plus,
    };
    Some(net_pieces(&edge, &row, partner, span, band))
}

fn net_pieces<T: Decide>(
    edge: &EdgeSpans<T>,
    plus: &PosedRow<T>,
    partner: Partner<'_, T>,
    span: (T, T),
    band: Band,
) -> Result<Vec<Piece<T>>, Indeterminate> {
    // The sine is read as `(N₊ × N₋)·C′`, the posed charts' normals turned
    // back to the faces' own. A plane that is the plus face swaps the
    // order.
    let flip = match &partner {
        Partner::Row(minus) => plus.flips != minus.flips,
        Partner::Plane { plus: first, .. } => plus.flips != *first,
    };
    let rows: Vec<&PosedRow<T>> = match &partner {
        Partner::Row(minus) => vec![plus, minus],
        Partner::Plane { .. } => vec![plus],
    };
    let mut pieces = Vec::new();
    for (index, stretch) in stretches(edge, &rows, span, band)?.into_iter().enumerate() {
        let on_edge = &edge.spans[stretch.parts[0].0];
        if let Partner::Plane { normal, origin, .. } = &partner {
            // The edge on the plane: its distance `(a − w·o)·n / w`, bounded
            // over the stretch by its numerator's hull over the least
            // weight.
            let (a, w) = &on_edge.point;
            let off = bvec_dot_const(&bvec_minus(a, &bvec_along(*origin, w)), *normal);
            let (lo, hi) = stretch.restrict(0, &off).hull();
            let least = stretch.restrict(0, w).hull().0;
            let gap = lo.abs().max(hi.abs()) / least;
            // question-mark: not-a-search — every stretch of the edge must lie on the plane.
            if crate::dihedral::decide_magnitude(CONTACT_ROW_ON_PLANE, Margin::of(gap), band)?
                != geom_core::k_stats::Magnitude::Zero
            {
                return Err(crate::dihedral_side::unread(CONTACT_ROW_ON_PLANE, band));
            }
        }
        let along = stretch.restrict_vec(0, &on_edge.tangent);
        let leaves = |k: usize| {
            let row = rows[k];
            stretch.restrict_vec(k + 1, &row.leaves[stretch.parts[k + 1].0])
        };
        // The stretch's sine, with the forms over its norms above and
        // below; `None` past the degree a product is exact at.
        let formed = || -> Option<Formed<T>> {
            let d_plus = leaves(0);
            let n_plus = bvec_cross(&along, &d_plus)?;
            Some(match &partner {
                Partner::Row(_) => {
                    let d_minus = leaves(1);
                    let n_minus = bvec_cross(&along, &d_minus)?;
                    (
                        bvec_dot(&along, &bvec_cross(&d_plus, &d_minus)?)?,
                        vec![bvec_dot(&along, &along)?],
                        vec![bvec_dot(&n_plus, &n_plus)?, bvec_dot(&n_minus, &n_minus)?],
                    )
                }
                Partner::Plane { normal, .. } => (
                    bvec_dot(&bvec_cross(&n_plus, &bvec_const(*normal))?, &along)?,
                    Vec::new(),
                    vec![bvec_dot(&n_plus, &n_plus)?, bvec_dot(&along, &along)?],
                ),
            })
        };
        let (raw, up, down) =
            formed().ok_or_else(|| crate::dihedral_side::unread(CONTACT_CROSSING, band))?;
        let sine = if flip { raw.scaled(-T::one()) } else { raw };
        let map = ParamMap::Affine(stretch.ends.0, stretch.ends.1);
        let origin = u32::try_from(index).unwrap_or(u32::MAX);
        pieces.push(Piece {
            open: stretch.open,
            ..Piece::first(origin, map, sine, (up, down))
        });
    }
    Ok(pieces)
}

// ---------------------------------------------------------------------
// The reader
// ---------------------------------------------------------------------

/// A stretch's sine, then the squared norms that bound it from above and
/// from below.
type Formed<T> = (Bern<T>, Vec<Bern<T>>, Vec<Bern<T>>);

/// A spline face's chart with its certified image of the edge: that the
/// face holds the edge's curve within the band, at the edge's own
/// parameter, is what the reading of its row stands on.
type Wall<'a, T> = (
    &'a geom::NurbsSurface<T>,
    &'a crate::pcurve_cache::PcurveCache<T>,
);

/// A spline face as a [`Wall`], where it has an image.
fn wall<'a, T: Real>(
    face: &'a Surface<T>,
    image: Option<&'a crate::pcurve_cache::PcurveCache<T>>,
) -> Option<Wall<'a, T>> {
    Some((face.spline_chart()?, image?))
}

/// **The contact of two faces along `carrier` over `span`, by whichever
/// identity means the geometry admits** (module docs): two analytic faces
/// along a line or a conic, two spline faces each holding the edge as a
/// row of its chart, or a spline face holding it as a row against a plane
/// (`image`, the face's image on the carrier's own parameter). `None` where neither reaches the edge, whatever its class:
/// there a crease is carried by the turn bound and a tangency is not
/// read.
pub(crate) fn contact_over<T: Decide>(
    faces: [(&Surface<T>, Option<&crate::pcurve_cache::PcurveCache<T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arms: ContactArms<T>,
    band: Band,
) -> Option<Result<Contact<T>, Indeterminate>> {
    let [(plus, image_plus), (minus, image_minus)] = faces;
    if conic_reaches([plus, minus], carrier) {
        let cover = conic_first_cut([plus, minus], carrier, span, band)?;
        let faces = AlongFaces {
            faces: [plus, minus],
            carrier,
            span,
        };
        return Some(cover.and_then(|cover| decide_cover(cover, arms, Some(faces), band)));
    }
    let plane = |face: &Surface<T>| match face {
        Surface::Plane { frame, .. } => Some((frame.axis(), frame.origin())),
        _ => None,
    };
    let cover = match (plane(plus), plane(minus)) {
        (None, Some(plane)) => {
            plane_cover(wall(plus, image_plus)?, plane, false, carrier, span, band)?
        }
        (Some(plane), None) => {
            plane_cover(wall(minus, image_minus)?, plane, true, carrier, span, band)?
        }
        _ => net_cover(
            [wall(plus, image_plus)?, wall(minus, image_minus)?],
            carrier,
            span,
            band,
        )?,
    };
    Some(cover.and_then(|cover| decide_cover(cover, arms, None, band)))
}

#[cfg(test)]
mod two_walls_rows;

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::*;
    use core::fmt::Debug;
    use geom_core::{Interval, Point3, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    fn c<T: Real>(x: f64) -> T {
        T::from_f64(x)
    }

    fn p<T: Real>([x, y, z]: [f64; 3]) -> Point3<T> {
        Point3::new(c(x), c(y), c(z))
    }

    fn v<T: Real>([x, y, z]: [f64; 3]) -> Vec3<T> {
        Vec3::new(c(x), c(y), c(z))
    }

    /// A frame at `o` along the unit `axis`, its reference square to it.
    fn frame<T: Decide>(o: [f64; 3], axis: [f64; 3]) -> geom::Frame<T> {
        let side = if axis[0].abs() < 0.9 {
            [1.0, 0.0, 0.0]
        } else {
            [0.0, 1.0, 0.0]
        };
        let a = Vec3::new(axis[0], axis[1], axis[2]);
        let u = Vec3::new(side[0], side[1], side[2]).cross(a).normalize();
        geom::Frame::new(p(o), v(axis), v([u.x, u.y, u.z]))
    }

    fn plane<T: Decide>(o: [f64; 3], n: [f64; 3]) -> Surface<T> {
        Surface::Plane { frame: frame(o, n) }
    }

    fn sphere<T: Decide>(o: [f64; 3], r: f64) -> Surface<T> {
        Surface::Sphere {
            frame: frame(o, [0.0, 0.0, 1.0]),
            radius: geom::Radius::fixture(c(r), Tol::witness()),
        }
    }

    fn cylinder<T: Decide>(o: [f64; 3], axis: [f64; 3], r: f64) -> Surface<T> {
        Surface::Cylinder {
            frame: frame(o, axis),
            radius: geom::Radius::fixture(c(r), Tol::witness()),
        }
    }

    fn cone<T: Decide>(apex: [f64; 3], half: f64) -> Surface<T> {
        Surface::Cone {
            frame: frame(apex, [0.0, 0.0, 1.0]),
            half_angle: geom::HalfAngle::fixture(c(half)),
        }
    }

    fn torus<T: Decide>(o: [f64; 3], major: f64, minor: f64) -> Surface<T> {
        Surface::Torus {
            frame: frame(o, [0.0, 0.0, 1.0]),
            ring: geom::RingTorus::fixture(c(major), c(minor), Tol::witness()),
        }
    }

    fn line<T: Decide>(o: [f64; 3], dir: [f64; 3]) -> Curve3<T> {
        let dir = geom::stated_direction(Vec3::new(dir[0], dir[1], dir[2]));
        Curve3::line(p(o), dir.fixture_at(T::from_f64))
    }

    /// The circle of radius `r` about the z axis at height `z`.
    fn circle<T: Decide>(z: f64, r: f64) -> Curve3<T> {
        Curve3::circle(
            p([0.0, 0.0, z]),
            v([0.0, 0.0, 1.0]),
            geom_core::Size::fixture(c(r)),
            v([1.0, 0.0, 0.0]),
        )
    }

    fn read<T: Decide>(
        faces: [&Surface<T>; 2],
        carrier: &Curve3<T>,
        span: (f64, f64),
    ) -> Result<Contact<T>, Indeterminate> {
        let arm = geom_core::test_support::fixture_lever(T::one());
        let arms = ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        };
        contact_over(
            [(faces[0], None), (faces[1], None)],
            carrier,
            (c(span.0), c(span.1)),
            arms,
            band(),
        )
        .expect("two analytic faces along a line or a conic")
    }

    /// A pair, the carrier they meet along and its span, named.
    type Case<T> = (&'static str, Surface<T>, Surface<T>, Curve3<T>, (f64, f64));

    fn crossing<T: Debug>(got: &Result<Contact<T>, Indeterminate>) -> bool {
        matches!(got, Ok(Contact::Crossing(_)))
    }

    fn touching<T: Debug>(got: &Result<Contact<T>, Indeterminate>) -> bool {
        matches!(got, Ok(Contact::Touching))
    }

    /// **Each analytic pair's closed-form row reads its class**, on every
    /// degree the identity takes: a line beside planes and quadrics, a
    /// circle beside quadrics (degree 3 in the half-angle form), a torus
    /// beside a plane (degree 5) and two tori (degree 7), each pair both
    /// crossing and touching, at both scalars.
    #[test]
    fn each_analytic_pair_reads_its_class_in_closed_form() {
        fn cases<T: Decide + Debug>() {
            let (h, s) = (0.5_f64, 0.75_f64.sqrt());
            let tau = core::f64::consts::TAU;
            let turn = (0.1, tau - 0.1);
            let crossing_cases: [Case<T>; 5] = [
                (
                    "two planes along a line",
                    plane([0.0; 3], [0.0, 0.0, 1.0]),
                    plane([0.0; 3], [1.0, 0.0, 0.0]),
                    line([0.0; 3], [0.0, 1.0, 0.0]),
                    (-1.0, 1.0),
                ),
                (
                    "a sphere and a plane along a parallel",
                    sphere([0.0; 3], 1.0),
                    plane([0.0, 0.0, h], [0.0, 0.0, 1.0]),
                    circle(h, s),
                    turn,
                ),
                (
                    "a cone and a plane along a parallel",
                    cone([0.0; 3], 0.5),
                    plane([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]),
                    circle(1.0, 0.5_f64.tan()),
                    turn,
                ),
                (
                    "a torus and a plane along a parallel",
                    torus([0.0; 3], 2.0, 1.0),
                    plane([0.0, 0.0, h], [0.0, 0.0, 1.0]),
                    circle(h, 2.0 + s),
                    turn,
                ),
                (
                    "two tori along a parallel",
                    torus([0.0; 3], 2.0, 1.0),
                    torus([0.0, 0.0, 1.5], 2.0, 1.0),
                    circle(0.75, 2.0 + (1.0 - 0.5625_f64).sqrt()),
                    turn,
                ),
            ];
            for (what, a, b, carrier, span) in &crossing_cases {
                let got = read([a, b], carrier, *span);
                assert!(crossing(&got), "{what}: {got:?}");
            }
            let touching_cases: [Case<T>; 4] = [
                (
                    "a cylinder and a plane along a ruling",
                    cylinder([0.0; 3], [0.0, 0.0, 1.0], 1.0),
                    plane([1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
                    line([1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
                    (-1.0, 1.0),
                ),
                (
                    "a sphere in a cylinder along its equator",
                    sphere([0.0; 3], 1.0),
                    cylinder([0.0; 3], [0.0, 0.0, 1.0], 1.0),
                    circle(0.0, 1.0),
                    turn,
                ),
                (
                    "a torus on a plane along its crown",
                    torus([0.0; 3], 2.0, 1.0),
                    plane([0.0, 0.0, 1.0], [0.0, 0.0, 1.0]),
                    circle(1.0, 2.0),
                    turn,
                ),
                (
                    "two stacked tori along their crowns",
                    torus([0.0; 3], 2.0, 1.0),
                    torus([0.0, 0.0, 2.0], 2.0, 1.0),
                    circle(1.0, 2.0),
                    turn,
                ),
            ];
            for (what, a, b, carrier, span) in &touching_cases {
                let got = read([a, b], carrier, *span);
                assert!(touching(&got), "{what}: {got:?}");
            }
        }
        cases::<f64>();
        cases::<Interval>();
    }

    /// **A mixed analytic edge turns at its exact bracket**: the
    /// cylinders `x² + y² = 1` and `y² + z² = 1` meet along the ellipse
    /// `(cos θ, sin θ, cos θ)`, where `(∇f₊ × ∇f₋)·C′ = −cos θ·(1 + sin²θ)`:
    /// they cross either way of `θ = π/2`, where they touch at `(0, 1, 0)`,
    /// and every station of the span reads a crossing. The reader finds
    /// the turn, the crossing's sign changing, in a bracket holding
    /// `π/2`; a span short of it crosses throughout.
    #[test]
    fn a_mixed_analytic_edge_turns_at_its_exact_bracket() {
        /// The turn's stretch on the carrier over the span past the
        /// touch, and the reading over a span short of it.
        fn case<T: Decide + Debug>() -> ((T, T), Result<Contact<T>, Indeterminate>) {
            let a = cylinder::<T>([0.0; 3], [0.0, 0.0, 1.0], 1.0);
            let b = cylinder::<T>([0.0; 3], [1.0, 0.0, 0.0], 1.0);
            let ellipse = Curve3::ellipse(
                p([0.0; 3]),
                v([-1.0, 0.0, 1.0]),
                geom_core::Size::fixture(c(2.0_f64.sqrt())),
                geom_core::Size::fixture(T::one()),
                v([1.0, 0.0, 1.0]),
            )
            .unwrap();
            let got = read([&a, &b], &ellipse, (0.3, core::f64::consts::PI - 0.3));
            let Ok(Contact::Mixed {
                params, sign: true, ..
            }) = got
            else {
                panic!("a turn through the touch: {got:?}");
            };
            (params, read([&a, &b], &ellipse, (0.3, 1.2)))
        }
        let half = core::f64::consts::FRAC_PI_2;
        let ((from, to), short) = case::<f64>();
        assert!(
            from <= half && half <= to && to - from < 0.01,
            "the bracket [{from}, {to}] holds π/2"
        );
        assert!(
            matches!(
                short,
                Ok(Contact::Crossing(Crossed {
                    sign: NonzeroSign::Negative,
                    ..
                }))
            ),
            "{short:?}"
        );
        let (_, short) = case::<Interval>();
        assert!(
            matches!(
                short,
                Ok(Contact::Crossing(Crossed {
                    sign: NonzeroSign::Negative,
                    ..
                }))
            ),
            "{short:?}"
        );
    }

    /// **A factor names the order it closes at.** Over `[0, 1]` the forms
    /// `x`, `x²` and `x³` close at the start at orders one, two and past
    /// what is read; each mirrored closes so at the finish, and each
    /// negated so with the other sign. Red if the order is not the first
    /// that is decided, on either sign, or either end is read as the other.
    #[test]
    fn a_factor_names_the_order_it_closes_at() {
        let arm = geom_core::Lever::curvature_radius(1.0);
        let reach = crate::ReachBounds::exact(arm);
        for (form, order) in [
            (vec![0.0, 1.0], Some(CloseOrder::First)),
            (vec![0.0, 0.0, 1.0], Some(CloseOrder::Second)),
            (vec![0.0, 0.0, 0.0, 1.0], None),
        ] {
            let mirrored: Vec<f64> = form.iter().rev().copied().collect();
            let negated = |form: &[f64]| form.iter().map(|b| -b).collect::<Vec<f64>>();
            let (above, below) = (NonzeroSign::Positive, NonzeroSign::Negative);
            for (form, end, other, sign) in [
                (negated(&form), End::Start, End::Finish, below),
                (negated(&mirrored), End::Finish, End::Start, below),
                (form, End::Start, End::Finish, above),
                (mirrored, End::Finish, End::Start, above),
            ] {
                let f = Factor {
                    form: Bern(form.clone()),
                    crossing: CrossingArm::Folded(LazyArm::known(arm), None),
                    touching: reach,
                    closes: Closes::EitherEnd,
                };
                let read = |end| end_read_factor(&f, reach, (1.0, 1.0), end, band());
                assert_eq!(
                    read(end),
                    order.map(|order| (sign, order)),
                    "{form:?} at {end:?}"
                );
                assert_eq!(read(other), None, "{form:?} at {other:?}");
            }
        }
    }

    /// **A cover with no analytic faces keeps no end** ([`CreaseCloses`]),
    /// though its sine closes at one. Red if the ends are kept without the
    /// faces.
    #[test]
    fn a_cover_of_a_spline_row_keeps_no_end() {
        let arm = geom_core::Lever::curvature_radius(1.0);
        let one = || vec![Bern::constant(1.0)];
        let piece = Piece::first(
            0,
            ParamMap::Affine(0.0, 1.0),
            Bern(vec![0.0, 1.0]),
            (one(), one()),
        );
        let arms = ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        };
        let got = decide_cover(vec![piece], arms, None, band());
        assert!(
            matches!(
                got,
                Ok(Contact::Crossing(Crossed {
                    sign: NonzeroSign::Positive,
                    closes: None,
                }))
            ),
            "{got:?}"
        );
    }

    /// A kind's name, a face of it, a carrier on it, and the carrier's span.
    type KindCase = (&'static str, Surface<f64>, Curve3<f64>, (f64, f64));

    /// **The polynomial gradient is the stations' normal**: at points of
    /// each face along a carrier it holds, `gradient` is parallel to
    /// [`crate::implicit::implicit_gradient`] and points the same way,
    /// for every analytic kind, on a line and on a conic. Red on a sign
    /// slip or a dropped term in any kind's formula, which the reader
    /// would otherwise meet only as an unread edge.
    #[test]
    fn the_polynomial_gradient_is_the_implicit_normal_on_every_kind() {
        let (h, s) = (0.5_f64, 0.75_f64.sqrt());
        let cases: [KindCase; 7] = [
            (
                "plane",
                plane([0.0, 0.0, 0.3], [0.0, 0.6, 0.8]),
                line([0.0, 0.0, 0.3], [1.0, 0.0, 0.0]),
                (-1.0, 1.0),
            ),
            ("sphere", sphere([0.0; 3], 1.0), circle(h, s), (0.2, 2.0)),
            (
                "cylinder, ruling",
                cylinder([0.0; 3], [0.0, 0.0, 1.0], 1.0),
                line([0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
                (-1.0, 1.0),
            ),
            (
                "cylinder, parallel",
                cylinder([0.0; 3], [0.0, 0.0, 1.0], 1.0),
                circle(0.3, 1.0),
                (0.2, 2.0),
            ),
            (
                "cone, parallel",
                cone([0.0; 3], 0.5),
                circle(1.0, 0.5_f64.tan()),
                (0.2, 2.0),
            ),
            (
                "torus, outer parallel",
                torus([0.0; 3], 2.0, 1.0),
                circle(h, 2.0 + s),
                (0.2, 2.0),
            ),
            (
                "torus, inner parallel",
                torus([0.0; 3], 2.0, 1.0),
                circle(-h, 2.0 - s),
                (0.2, 2.0),
            ),
        ];
        let at = |b: &Bern<f64>, x: f64| *b.split_at(x).0.0.last().unwrap();
        for (what, face, carrier, span) in &cases {
            let h = match carrier {
                Curve3::Line(_) => line_piece(carrier, *span),
                _ => conic_piece(carrier.conic().unwrap(), *span).0,
            };
            let g = gradient(face, &h).unwrap();
            for x in [0.1, 0.5, 0.9] {
                let q = at(&h.q, x);
                let point = Point3::new(at(&h.x[0], x) / q, at(&h.x[1], x) / q, at(&h.x[2], x) / q);
                let field = Vec3::new(at(&g[0], x), at(&g[1], x), at(&g[2], x));
                let normal = crate::implicit::implicit_gradient(face, point);
                let (a, b) = (field.normalize(), normal.normalize());
                assert!(
                    a.cross(b).norm() < 1e-9,
                    "{what} at {x}: {a:?} against {b:?}"
                );
                assert!(
                    a.dot(b) > 0.0,
                    "{what} at {x}: the gradient turned: {a:?} against {b:?}"
                );
            }
        }
    }

    /// The lemon of signed major radius `−½` and minor radius `1` about
    /// the z axis: the arc of each meridian circle (centre `½` off the axis
    /// on the far side, radius `1`) that keeps to the near side of the
    /// axis, between its poles at `z = ±√3/2`.
    fn lemon() -> Surface<f64> {
        Surface::Spindle {
            frame: frame([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            sheet: geom::SpindleSheet::fixture(-0.5, 1.0, Tol::witness()),
        }
    }

    /// **A spindle reads its normal field** (C7): along a meridian that
    /// runs pole to pole, the meridian sphere's gradient `p − c`, nonzero
    /// at the poles where the quartic's gradient vanishes, so the lemon's
    /// cap rim against the meridian plane reads a crossing over its whole
    /// edge, poles included; along a latitude, the quartic's gradient
    /// signed for the lemon, so the lemon's equator against the plane
    /// `z = 0` reads one too.
    #[test]
    fn a_spindle_reads_its_normal_field_pole_to_pole() {
        let lemon = lemon();
        let cap = plane([0.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let third = core::f64::consts::FRAC_PI_3;
        let meridian = Curve3::circle(
            p([-0.5, 0.0, 0.0]),
            v([0.0, 1.0, 0.0]),
            geom_core::Size::fixture(1.0),
            v([1.0, 0.0, 0.0]),
        );
        let rim = read([&lemon, &cap], &meridian, (-third, third));
        assert!(crossing(&rim), "the cap rim, pole to pole: {rim:?}");
        let floor = plane([0.0, 0.0, 0.0], [0.0, 0.0, 1.0]);
        let equator = read(
            [&lemon, &floor],
            &circle(0.0, 0.5),
            (0.0, core::f64::consts::TAU),
        );
        assert!(crossing(&equator), "the equator: {equator:?}");
    }

    /// **A meridian quantity decided off zero settles the field whatever
    /// the others read.** A circle of radius `2` about the lemon's centre
    /// (its minor radius `1`, so the radius is decided off it) whose
    /// plane tilts off the axis by a sine inside the escalation band, the
    /// first quantity read: the lemon's signed gradient. Red where the
    /// quantities are read in turn and the first undecided one ends the
    /// read.
    #[test]
    fn a_decided_quantity_rules_out_a_meridian_past_an_undecided_one() {
        let band = band();
        let tilt = 0.5 * (band.zero() + band.escalate());
        let normal = Vec3::new(0.0, (1.0 - tilt * tilt).sqrt(), tilt);
        let carrier = Curve3::circle(
            p([0.0, 0.0, 0.0]),
            v([normal.x, normal.y, normal.z]),
            geom_core::Size::fixture(2.0),
            v([1.0, 0.0, 0.0]),
        );
        let read = field(&lemon(), &carrier, band);
        assert!(matches!(read, Ok(Field::Negated)), "{read:?}");
    }

    /// **One wall of a pair along an edge**: a chart of degree 1 each way,
    /// its row's points on `knots`, `weight` the row's, and the step it
    /// takes off the row at each.
    #[derive(Clone)]
    struct Strip {
        knots: Vec<f64>,
        row: Vec<[f64; 3]>,
        weight: f64,
        steps: Vec<[f64; 3]>,
        /// Whether the row runs against the edge.
        backwards: bool,
    }

    impl Strip {
        /// The row `x` at each of `knots`, every step `step`.
        fn along(knots: &[f64], step: [f64; 3]) -> Self {
            Self {
                knots: knots.to_vec(),
                row: knots.iter().map(|&x| [x, 0.0, 0.0]).collect(),
                weight: 1.0,
                steps: vec![step; knots.len()],
                backwards: false,
            }
        }

        fn degree_one<T: Decide>(breaks: &[f64]) -> geom_core::spline::Knots<T> {
            let last = breaks.len() - 1;
            let run = |(i, &k): (usize, &f64)| {
                let times = if i == 0 || i == last { 2 } else { 1 };
                (c(k), core::num::NonZeroUsize::new(times).unwrap())
            };
            geom_core::spline::Knots::new(breaks.iter().enumerate().map(run).collect(), 1).unwrap()
        }

        fn surface<T: Decide>(&self) -> Surface<T> {
            let (mut row, mut steps) = (self.row.clone(), self.steps.clone());
            let mut knots = self.knots.clone();
            if self.backwards {
                row.reverse();
                steps.reverse();
                knots = knots.iter().rev().map(|k| -k).collect();
            }
            let control = row
                .iter()
                .zip(&steps)
                .flat_map(|(&q, d)| [p(q), p(core::array::from_fn(|k| q[k] + d[k]))])
                .collect();
            let weights = (0..row.len()).flat_map(|_| [c(self.weight), T::one()]);
            let chart = geom::NurbsSurface::new(
                Self::degree_one(&knots),
                Self::degree_one(&[0.0, 1.0]),
                control,
                weights.collect(),
            );
            Surface::Nurbs(std::sync::Arc::new(chart.unwrap()))
        }

        /// The row's own curve.
        fn curve<T: Decide>(&self) -> Curve3<T> {
            let control = self.row.iter().map(|&q| p(q)).collect();
            let weights = vec![T::one(); self.row.len()];
            Curve3::Nurbs(std::sync::Arc::new(
                geom::NurbsCurve3::new(Self::degree_one(&self.knots), control, weights).unwrap(),
            ))
        }

        /// The row's image of the edge `span`, whose parameter is the row's.
        fn image<T: Decide>(&self, (a, b): (f64, f64)) -> crate::Pcurve<T> {
            let way = if self.backwards { -1.0 } else { 1.0 };
            crate::Pcurve::iso_row(T::zero(), (c(way * a), c(way * b)), (c(a), c(b)))
        }
    }

    /// Two walls read along `carrier` over `span`, at a reach of one, each
    /// certified to hold it.
    fn read_strips<T: Decide>(
        [plus, minus]: &[Strip; 2],
        carrier: &Curve3<T>,
        span: (f64, f64),
    ) -> Result<Contact<T>, Indeterminate> {
        let arm = geom_core::test_support::fixture_lever(T::one());
        let ends = (c(span.0), c(span.1));
        let (sp, sm) = (plus.surface::<T>(), minus.surface::<T>());
        let held = |strip: &Strip, face: &Surface<T>| {
            crate::PcurveCache::certify(strip.image(span), ends.0, ends.1, carrier, face, band())
                .unwrap()
        };
        contact_over(
            [
                (&sp, Some(&held(plus, &sp))),
                (&sm, Some(&held(minus, &sm))),
            ],
            carrier,
            ends,
            ContactArms {
                crossing: LazyArm::known(arm),
                touching: crate::ReachBounds::exact(arm),
            },
            band(),
        )
        .expect("a row of both walls")
    }

    /// What a pair reads at every scalar, either wall first: `None` where it
    /// is no one class.
    fn at_every_scalar(pair: &[Strip; 2]) -> Vec<(String, Option<bool>)> {
        fn read<T: Decide>(pair: &[Strip; 2]) -> Option<bool> {
            let span = (pair[0].knots[0], pair[0].knots[pair[0].knots.len() - 1]);
            let edge = Curve3::line(p([0.0; 3]), geom_core::UnitVec3::exact_x());
            match read_strips::<T>(pair, &edge, span) {
                Ok(Contact::Crossing(_)) => Some(true),
                Ok(Contact::Touching) => Some(false),
                _ => None,
            }
        }
        let budget = geom_core::SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let turned = [pair[1].clone(), pair[0].clone()];
        [("", pair), (", the other wall first", &turned)]
            .into_iter()
            .flat_map(|(which, pair)| {
                [
                    ("f64", read::<f64>(pair)),
                    ("Interval", read::<Interval>(pair)),
                    ("Dual64", read::<geom_core::Dual64>(pair)),
                    (
                        "Sym<Interval>",
                        geom_core::sym::with_session(budget, || {
                            read::<geom_core::Sym<Interval>>(pair)
                        })
                        .0,
                    ),
                ]
                .map(|(scalar, got)| (format!("{scalar}{which}"), got))
            })
            .collect()
    }

    /// **Two walls whose copies of the edge differ meet as they would if
    /// they agreed**: a copy a few ulps off, one in other weights, one on
    /// other knots, and one run the other way, each a touch where the walls
    /// go on flat and a crossing where they part at a right angle, at every
    /// scalar. Red where the copies are compared with each other.
    #[test]
    fn a_walls_copy_of_the_edge_is_not_the_other_walls() {
        let knots = [0.0, 0.5, 1.0];
        let plus = Strip::along(&knots, [0.0, 1.0, 0.0]);
        for (step, crosses) in [([0.3, -1.0, 0.0], false), ([0.3, 0.0, 1.0], true)] {
            let same = Strip::along(&knots, step);
            let mut ulps = same.clone();
            for q in &mut ulps.row {
                *q = [q[0] + 3.0e-16, q[1] - 2.0e-16, q[2] + 4.0e-16];
            }
            let weights = Strip {
                weight: 0.37,
                ..same.clone()
            };
            let other_knots = Strip::along(&[0.0, 0.2, 0.5, 0.7, 1.0], step);
            let backwards = Strip {
                backwards: true,
                ..other_knots.clone()
            };
            for (what, minus) in [
                ("the same", same),
                ("ulps", ulps),
                ("weights", weights),
                ("knots", other_knots),
                ("backwards", backwards),
            ] {
                for (scalar, got) in at_every_scalar(&[plus.clone(), minus]) {
                    assert_eq!(got, Some(crosses), "{what}, step {step:?}, at {scalar}");
                }
            }
        }
    }

    /// **A copy that strays from the edge within the band turns no wall**:
    /// the minus wall's row ripples by 0.9 of the band up and down over
    /// spans of a micrometre, so its own normal, its step leaning along the
    /// row, stands off the plus wall's by a sine of 1e-3; the walls lie in
    /// one plane to within the band and touch. The same row under a wall
    /// that leans off the plane by that sine crosses. Red where a wall's
    /// normal is read from its own row's tangent.
    #[test]
    fn a_ripple_within_the_band_is_a_touch_and_a_lean_past_it_a_crossing() {
        let e = band().zero();
        let knots: Vec<f64> = (0..=8).map(|i| f64::from(i) * 1e3 * e).collect();
        let plus = Strip::along(&knots, [0.0, 1.0, 0.0]);
        let rippled = |lean: f64| {
            let mut wall = Strip::along(&knots, [1.0, -1.0, lean]);
            for (i, q) in wall.row.iter_mut().enumerate() {
                q[2] = if i % 2 == 0 { 0.9 * e } else { -0.9 * e };
            }
            wall
        };
        for (scalar, got) in at_every_scalar(&[plus.clone(), rippled(0.0)]) {
            assert_eq!(got, Some(false), "a ripple, at {scalar}");
        }
        for (scalar, got) in at_every_scalar(&[plus.clone(), rippled(1e-3)]) {
            assert_eq!(got, Some(true), "a lean, at {scalar}");
        }
    }

    /// Two walls over the row `[0,0,0] → [1,0,0] → [2,0,0]` on `knots`,
    /// each stepping off it by `steps`, read along that row.
    fn read_on_knots<T: Decide>(
        knots: [f64; 3],
        steps: [[[f64; 3]; 3]; 2],
    ) -> Result<Contact<T>, Indeterminate> {
        let pair = steps.map(|steps| Strip {
            row: (0..3).map(|i| [f64::from(i), 0.0, 0.0]).collect(),
            steps: steps.to_vec(),
            ..Strip::along(&knots, [0.0; 3])
        });
        read_strips::<T>(&pair, &pair[0].curve(), (knots[0], knots[2]))
    }

    /// A step off the row to `y` and up by `z` at each control point.
    fn off(y: f64, z: [f64; 3]) -> [[f64; 3]; 3] {
        z.map(|z| [0.0, y, z])
    }

    /// **A knot span at an end of the edge is read however short it is in
    /// the parameter**: a metre long in space and ε/2 long in the
    /// parameter, it holds the turn of a crease whose sine is of one sign
    /// over the other span, at either end of the edge. Red (one crossing
    /// over the whole edge) where the span is placed by its parameters.
    #[test]
    fn a_short_knot_span_at_an_end_is_read() {
        fn case<T: Decide + Debug>() {
            let sliver = 0.5 * band().zero();
            let flat = off(1.0, [0.0; 3]);
            for (knots, lean) in [
                ([0.0, 1.0, 1.0 + sliver], [0.5, 0.5, -0.5]),
                ([0.0, sliver, 1.0], [-0.5, 0.5, 0.5]),
            ] {
                let got = read_on_knots::<T>(knots, [flat, off(-1.0, lean)]);
                assert!(
                    !matches!(got, Ok(Contact::Crossing(_) | Contact::Touching)),
                    "one class over an edge whose sine turns: {got:?}"
                );
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **A wall that leans over a span short in the parameter touches
    /// nothing there**: it leans 45° at the edge's end and lies flat over
    /// the other span. Red (a touch) where the span is placed by its
    /// parameters.
    #[test]
    fn a_lean_over_a_short_knot_span_is_no_touch() {
        fn case<T: Decide + Debug>() {
            let got = read_on_knots::<T>(
                [0.0, 0.5 * band().zero(), 1.0],
                [off(1.0, [0.0; 3]), off(-1.0, [1.0, 0.0, 0.0])],
            );
            assert!(!touching(&got), "a touch over a wall leaning 45°: {got:?}");
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **A row on a short parameter domain is read as on a long one**: the
    /// same crease with every knot scaled to a domain of ε/2, read a
    /// crossing. Red (undecided) where the way along the row, or a span's
    /// place, is read off the parameter.
    #[test]
    fn a_crease_reads_alike_on_a_domain_of_any_length() {
        fn case<T: Decide + Debug>() {
            for scale in [1.0, 0.5 * band().zero(), 1e6] {
                let got = read_on_knots::<T>(
                    [0.0, 0.25 * scale, scale],
                    [off(1.0, [0.0; 3]), off(-1.0, [0.5; 3])],
                );
                assert!(crossing(&got), "{scale}: {got:?}");
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// A row along `x` and an edge on it: its degree, its knots (each inner
    /// one simple), its control points' `x` and weights, and the row's
    /// parameters at the edge's two ends.
    #[derive(Clone, Debug)]
    struct Row {
        degree: usize,
        knots: Vec<f64>,
        x: Vec<f64>,
        weights: Vec<f64>,
        ends: (f64, f64),
    }

    impl Row {
        /// A row of degree 1 and equal weights.
        fn of(knots: &[f64], x: &[f64], ends: (f64, f64)) -> Self {
            Self {
                degree: 1,
                knots: knots.to_vec(),
                x: x.to_vec(),
                weights: vec![1.0; x.len()],
                ends,
            }
        }

        /// The wall stepping off the row by `step` at each control point.
        fn wall<T: Decide>(&self, step: &[[f64; 3]]) -> geom::NurbsSurface<T> {
            let runs = |knots: &[f64], degree: usize| {
                let n = knots.len() - 1;
                let run = |(i, &k): (usize, &f64)| {
                    let times = if i == 0 || i == n { degree + 1 } else { 1 };
                    (c(k), core::num::NonZeroUsize::new(times).unwrap())
                };
                geom_core::spline::Knots::new(knots.iter().enumerate().map(run).collect(), degree)
                    .unwrap()
            };
            let control = self.x.iter().zip(step);
            geom::NurbsSurface::new(
                runs(&self.knots, self.degree),
                runs(&[0.0, 1.0], 1),
                control
                    .flat_map(|(&x, &[dx, dy, dz])| [p([x, 0.0, 0.0]), p([x + dx, dy, dz])])
                    .collect(),
                self.weights.iter().flat_map(|&w| [c(w), c(w)]).collect(),
            )
            .unwrap()
        }

        /// The row's own curve on its own parameter, run the way the edge
        /// runs along it, and the edge's span on it.
        fn edge<T: Decide>(&self) -> (Curve3<T>, (T, T)) {
            let wall = self.wall::<T>(&vec![[0.0, 1.0, 0.0]; self.x.len()]);
            let backwards = self.ends.1 < self.ends.0;
            let way = if backwards { -1.0 } else { 1.0 };
            let wall = if backwards { wall.reversed_u() } else { wall };
            let curve = geom::NurbsCurve3::new(
                wall.knot_values_u().clone(),
                wall.control().iter().step_by(2).copied().collect(),
                wall.weights().iter().step_by(2).copied().collect(),
            );
            let span = (c(way * self.ends.0), c(way * self.ends.1));
            (Curve3::Nurbs(std::sync::Arc::new(curve.unwrap())), span)
        }

        /// The two walls read along the edge, at a reach of one; `None`
        /// where the edge is too short for its image to be certified.
        fn read<T: Decide>(
            &self,
            steps: [&[[f64; 3]]; 2],
        ) -> Option<Result<Contact<T>, Indeterminate>> {
            let (carrier, span) = self.edge::<T>();
            let ends = (c(self.ends.0), c(self.ends.1));
            let image = crate::Pcurve::iso_row(T::zero(), ends, span);
            let [plus, minus] =
                steps.map(|step| Surface::Nurbs(std::sync::Arc::new(self.wall::<T>(step))));
            let held = |wall: &Surface<T>| {
                crate::PcurveCache::certify(image.clone(), span.0, span.1, &carrier, wall, band())
                    .ok()
            };
            let (held_plus, held_minus) = (held(&plus)?, held(&minus)?);
            let arm = geom_core::test_support::fixture_lever(T::one());
            contact_over(
                [(&plus, Some(&held_plus)), (&minus, Some(&held_minus))],
                &carrier,
                span,
                ContactArms {
                    crossing: LazyArm::known(arm),
                    touching: crate::ReachBounds::exact(arm),
                },
                band(),
            )
        }

        /// The crease between a flat wall and one leaning up from it, read
        /// along the edge.
        fn crease<T: Decide>(&self) -> Option<Result<Contact<T>, Indeterminate>> {
            let n = self.x.len();
            self.read([&vec![[0.0, 1.0, 0.0]; n], &vec![[0.0, -1.0, 0.5]; n]])
        }
    }

    /// The one sign `got` crosses at.
    fn way<T: Decide>(got: &Result<Contact<T>, Indeterminate>) -> Option<NonzeroSign> {
        match got {
            Ok(Contact::Crossing(k)) => Some(k.sign),
            _ => None,
        }
    }

    /// **What is left out at an end is measured on its own spans**, not at
    /// the speed of the span it is left out before: an edge that ends ε/2
    /// past a knot, and one whose end span is ε/2 long, beside a span four
    /// times as fast, or a parameter of 2ε long, each read their crossing.
    /// Red (undecided) where the edge's end is placed against the first span
    /// read as a signed difference.
    #[test]
    fn an_end_left_out_beside_a_fast_span_is_read() {
        fn case<T: Decide + Debug>() {
            let e = band().zero();
            let knots = [0.0, 1.0, 2.0];
            for row in [
                Row::of(&knots, &[0.0, 1.0, 5.0], (1.0 - 0.5 * e, 2.0)),
                Row::of(&knots, &[0.0, 4.0, 5.0], (0.0, 1.0 + 0.5 * e)),
                Row::of(&[0.0, 0.5 * e, 1.0], &[0.0, 0.5 * e, 4.0], (0.0, 1.0)),
                Row::of(&[0.0, 2.0 * e, 1.0], &[0.0, 0.5 * e, 1.0], (0.0, 1.0)),
            ] {
                let got = row.crease::<T>().expect("the edge is held");
                assert_eq!(way(&got), Some(NonzeroSign::Positive), "{row:?}: {got:?}");
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **The way along a row is the length the edge runs, signed**: an edge
    /// against the row reads the sine the other way.
    #[test]
    fn the_way_is_the_length_the_edge_runs() {
        fn case<T: Decide + Debug>() {
            let knots = [0.0, 1.0, 2.0];
            let read = |x: &[f64], ends| {
                let got = Row::of(&knots, x, ends).crease::<T>();
                way(&got.unwrap_or_else(|| panic!("{x:?}, {ends:?}: the edge is held")))
            };
            let even = [0.0, 1.0, 2.0];
            assert_eq!(read(&even, (0.0, 2.0)), Some(NonzeroSign::Positive));
            assert_eq!(read(&even, (2.0, 0.0)), Some(NonzeroSign::Negative));
        }
        case::<f64>();
        case::<Interval>();
    }

    /// A row of degree one to three and up to four spans, weighted half the
    /// time, its steps along `x` and its spans anywhere from a twentieth of
    /// the band to a metre, with an edge on it, either way along, whose ends
    /// lie at or near its knots or anywhere.
    fn drawn(rng: &mut test_utils::fuzz::Rng) -> Row {
        let e = band().zero();
        let size = |rng: &mut test_utils::fuzz::Rng| match rng.below(3) {
            0 => rng.log_uniform(0.05 * e, 20.0 * e),
            _ => rng.log_uniform(1e-2, 1.0),
        };
        let climb = |rng: &mut test_utils::fuzz::Rng, steps: usize| {
            let mut at = vec![0.0];
            for _ in 0..steps {
                at.push(at[at.len() - 1] + size(rng));
            }
            at
        };
        let (degree, spans) = (1 + rng.below(3), 1 + rng.below(4));
        let knots = climb(rng, spans);
        let x = climb(rng, spans + degree - 1);
        let weighted = rng.below(2) == 0;
        let weights = x
            .iter()
            .map(|_| {
                if weighted {
                    rng.log_uniform(0.3, 3.0)
                } else {
                    1.0
                }
            })
            .collect();
        let end = |rng: &mut test_utils::fuzz::Rng| {
            let (knot, to) = (knots[rng.below(spans + 1)], knots[spans]);
            let near = rng.log_uniform(0.1 * e, 30.0 * e);
            [knot, knot - near, knot + near, rng.range(0.0, to)][rng.below(4)].clamp(0.0, to)
        };
        let ends = (end(rng), end(rng));
        Row {
            degree,
            knots,
            x,
            weights,
            ends,
        }
    }

    /// **A class read along a row holds at the row's points**: the dihedral's
    /// sine at samples past the band from both of the edge's ends is of the
    /// sign a crossing is read at, and within the band under a touch. One
    /// wall is flat and the other steps off it by the same lean throughout,
    /// or by another at one control point. Red where a span is placed by its
    /// parameters, and where the way along the row is lost.
    #[test]
    fn a_class_read_along_a_row_holds_at_its_points() {
        let mut rng = test_utils::fuzz::start("contact_row_class");
        let (zero, escalate) = (1.01 * band().zero(), 1.01 * band().escalate());
        let mut read = [0; 2];
        for _ in 0..test_utils::fuzz::scaled(1500) {
            let row = drawn(&mut rng);
            let n = row.x.len();
            let (lean, odd) = [(0.5, 0.5), (0.5, -0.5), (0.0, 0.5)][rng.below(3)];
            let mut step = vec![[0.0, -1.0, lean]; n];
            step[rng.below(n)][2] = odd;
            let flat = vec![[0.0, 1.0, 0.0]; n];
            let Some(got) = row.read::<f64>([&flat, &step]) else {
                continue;
            };
            let wrong = |sine: f64| match &got {
                Ok(Contact::Crossing(k)) if k.sign == NonzeroSign::Positive => sine < -zero,
                Ok(Contact::Crossing(_)) => sine > zero,
                Ok(Contact::Touching) => sine.abs() > escalate,
                _ => false,
            };
            read[0] += usize::from(crossing(&got));
            read[1] += usize::from(touching(&got));
            let walls = [&flat, &step].map(|step| row.wall::<f64>(step));
            let (from, to) = (row.ends.0, row.ends.1);
            let mut at = vec![from, to];
            at.extend(row.knots.iter().filter(|&&k| (k - from) * (k - to) < 0.0));
            at.sort_by(f64::total_cmp);
            let x = |u: f64| walls[0].eval(u, 0.0).x;
            for part in at.windows(2) {
                for k in 0..8 {
                    let u = part[0] + (part[1] - part[0]) * (f64::from(k) + 0.5) / 8.0;
                    if (x(u) - x(from)).abs() <= zero || (x(u) - x(to)).abs() <= zero {
                        continue;
                    }
                    let [a, b] = [&walls[0], &walls[1]].map(|wall| wall.ders(u, 0.0));
                    let [m, n] = [&a, &b].map(|j| j.du.cross(j.dv).normalize());
                    let along = a.du.normalize() * (to - from).signum();
                    let sine = m.cross(n).dot(along);
                    assert!(
                        !wrong(sine),
                        "{row:?}, {step:?}: {got:?}, the sine {sine:e} at {u} ({})",
                        test_utils::fuzz::replay()
                    );
                }
            }
        }
        assert!(read.iter().all(|&n| n > 0), "crossings, touches: {read:?}");
    }

    /// Two walls with a kink across the edge each, `kinks` along it, flat up
    /// to it and one leaning after: the plus wall's leaves the plane by `up`
    /// and the minus wall's by `down` a unit past the kink.
    fn kinked(kinks: [f64; 2], [up, down]: [f64; 2]) -> [Strip; 2] {
        let wall = |kink: f64, y: f64, z: f64| {
            let mut wall = Strip::along(&[0.0, kink, 1.0], [0.0, y, 0.0]);
            wall.steps[2][2] = z;
            wall
        };
        [wall(kinks[0], 1.0, up), wall(kinks[1], -1.0, down)]
    }

    /// **Two walls' breakpoints are one cut within the band, and where the
    /// length between them is undecided every pairing across it is read**,
    /// at every scalar. Walls that crease stay a crease with their knots
    /// apart by half the band, by five and by a hundred. Walls that turn
    /// together past a kink touch where their knots agree within the band,
    /// and where they climb there together, 45° in a tenth of the band. That
    /// climb five bands apart leaves one wall flat beside the other steep, and
    /// a pairing reads it, so the edge has no class; which pairing the edge
    /// holds is not decided, so it is not refused as one that turns.
    #[test]
    fn two_walls_breakpoints_beside_each_other_are_read_either_way_round() {
        let e = band().zero();
        for apart in [0.5, 5.0, 100.0, -0.5, -5.0, -100.0] {
            let mut pair = [0.5, 0.5 + apart * e].map(|knot| {
                let y = if knot > 0.5 { -1.0 } else { 1.0 };
                Strip::along(&[0.0, knot, 1.0], [0.0, y, 0.0])
            });
            for step in &mut pair[1].steps {
                step[2] = 0.5;
            }
            for (scalar, got) in at_every_scalar(&pair) {
                assert_eq!(got, Some(true), "{apart} bands apart, at {scalar}");
            }
        }
        // The lean past the kink grows with the distance from it, so the
        // walls stay in one tangent plane: `z = ±y·s`.
        for (apart, touches) in [(0.0, Some(false)), (0.5, Some(false)), (-0.5, Some(false))] {
            let pair = kinked([0.5, 0.5 + apart * e], [0.5, -0.5]);
            for (scalar, got) in at_every_scalar(&pair) {
                assert_eq!(got, touches, "{apart} bands apart, at {scalar}");
            }
        }
        // A climb: each wall flat up to a span a tenth of the band long, and
        // steep past it.
        let steep = |knot: f64, y: f64| {
            let mut wall = Strip::along(&[0.0, knot, knot + 0.1 * e, 1.0], [0.0, y, 0.0]);
            wall.steps[2][2] = 0.5 * y;
            wall.steps[3][2] = 0.5 * y;
            wall
        };
        for (apart, reads) in [
            (0.0, Some(false)),
            (0.5, Some(false)),
            (-0.5, Some(false)),
            (-0.168, Some(false)),
            (5.0, None),
            (-5.0, None),
        ] {
            let pair = [steep(0.5, 1.0), steep(0.5 + apart * e, -1.0)];
            for (scalar, got) in at_every_scalar(&pair) {
                assert_eq!(got, reads, "a climb {apart} bands apart, at {scalar}");
            }
        }
        let pair = [steep(0.5, 1.0), steep(0.5 + 5.0 * e, -1.0)];
        let got = read_strips::<f64>(&pair, &line([0.0; 3], [1.0, 0.0, 0.0]), (0.0, 1.0));
        assert!(
            matches!(&got, Err(cause) if cause.predicate == Some(CONTACT_ROW_ORDER)),
            "{got:?}"
        );
    }

    /// **One twisted surface cut into two walls along the edge touches
    /// itself, wherever each wall's knots lie**: each wall has a knot in
    /// the middle of a climb that its shape does not turn at, half a band
    /// from the other's, five or a hundred. The climb is 45° over the edge,
    /// or over sixty bands of it. Red where the stretch before an open cut
    /// reads each wall up to its own breakpoint, so one wall five bands
    /// behind the other. Half a band apart is one cut, so there one wall is
    /// read half a band behind the other, and up the steep climb that is a
    /// lean past the band: the edge is given no class
    /// (`work/embedsmooth/one-steep-surface-on-two-knots-within-the-band-is-given-no-class.md`).
    #[test]
    fn a_twisted_surface_cut_along_the_edge_touches_itself_on_knots_of_its_own() {
        let e = band().zero();
        for over in [1.0, 60.0 * e] {
            // The climb is centred on 0, where its knots are exact at every band.
            let height = |x: f64| (x / over + 0.5).clamp(0.0, 1.0);
            let wall = |knot: f64, y: f64| {
                let mut knots = vec![-0.5, -over / 2.0, over / 2.0, knot, 0.5];
                knots.sort_by(f64::total_cmp);
                knots.dedup();
                let mut wall = Strip::along(&knots, [0.0, y, 0.0]);
                for (step, &x) in wall.steps.iter_mut().zip(&knots) {
                    step[2] = y * height(x);
                }
                wall
            };
            for apart in [0.5, 5.0, 100.0] {
                let pair = [wall(0.0, 1.0), wall(apart * e, -1.0)];
                for (scalar, got) in at_every_scalar(&pair) {
                    let reads = (over == 1.0 || apart > 1.0).then_some(false);
                    assert_eq!(
                        got, reads,
                        "a climb over {over}, knots {apart} bands apart, at {scalar}"
                    );
                }
            }
        }
    }

    /// **A knot near an end of the edge leaves it its class**, however near:
    /// the length between them within the band, in it, or past it. Red where
    /// a length in band at an end is refused, and not read either way.
    #[test]
    fn a_knot_near_the_edges_end_leaves_it_its_class() {
        let e = band().zero();
        for k in [0.5, 2.0, 5.0, 9.0, 20.0, 200.0] {
            for at in [1.0 - k * e, k * e] {
                for (step, crosses) in [([0.0, 0.0, 1.0], true), ([0.0, -1.0, 0.0], false)] {
                    let pair = [
                        Strip::along(&[0.0, at, 1.0], [0.0, 1.0, 0.0]),
                        Strip::along(&[0.0, 1.0], step),
                    ];
                    for (scalar, got) in at_every_scalar(&pair) {
                        assert_eq!(
                            got,
                            Some(crosses),
                            "a knot at {at}, {k} bands in, at {scalar}"
                        );
                    }
                }
            }
        }
    }

    /// **A cut left open takes in every breakpoint it may lie across**: one
    /// wall climbs 45° three bands past a knot of its own and the other
    /// five, each in a tenth of the band, so for two bands one wall is
    /// steep beside the other flat. Red (a touch) where the second
    /// breakpoint of one wall inside the cut is read as a cut of its own.
    #[test]
    fn a_climb_inside_an_open_cut_is_read() {
        let e = band().zero();
        let wall = |knots: &[f64], y: f64, from: usize| {
            let knots: Vec<f64> = knots.iter().map(|&k| 0.5 + k * e).collect();
            let knots = [&[0.0], &knots[..], &[1.0]].concat();
            let mut wall = Strip::along(&knots, [0.0, y, 0.0]);
            for step in &mut wall.steps[from..] {
                step[2] = y;
            }
            wall
        };
        let pair = [wall(&[0.0, 3.0, 3.1], 1.0, 3), wall(&[5.0, 5.1], -1.0, 2)];
        for (scalar, got) in at_every_scalar(&pair) {
            assert_eq!(got, None, "at {scalar}");
        }
    }

    /// **An edge whose length moves is read over the box, its walls on
    /// knots of their own**: a line of `1 ± 1e-3`, each wall's row
    /// stretched with it, a touch and a crossing. Red where two breakpoints
    /// have to be told apart before a stretch is read.
    #[test]
    fn a_moving_edges_walls_need_no_common_knots() {
        let budget = geom_core::SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        type T = geom_core::Sym<Interval>;
        let read = |step: [f64; 3]| {
            let half = 1e-3;
            let long = T::param_over(
                geom_core::ParamSymbol::new(test_utils::symbol_id("a_moving_edge")),
                Interval::from_bounds(1.0 - half, 1.0 + half),
                1.0 - half,
                1.0 + half,
            );
            let wall = |knots: &[f64], [dx, dy, dz]: [f64; 3]| {
                let control = knots.iter().flat_map(|&k| {
                    let x = long * c::<T>(k);
                    [
                        Point3::new(x, T::zero(), T::zero()),
                        Point3::new(x + c(dx), c(dy), c(dz)),
                    ]
                });
                let chart = geom::NurbsSurface::new(
                    Strip::degree_one(knots),
                    Strip::degree_one(&[0.0, 1.0]),
                    control.collect(),
                    vec![T::one(); 2 * knots.len()],
                );
                chart.unwrap()
            };
            let plus = wall(&[0.0, 0.5, 1.0], [0.0, 1.0, 0.0]);
            let minus = wall(&[0.0, 0.2, 0.7, 1.0], step);
            let edge = Curve3::line(p([0.0; 3]), geom_core::UnitVec3::exact_x());
            let ends = (T::zero(), long);
            // Each image as it is stated: certifying one over the box is
            // `work/pcert/a-line-row-on-an-inner-knot-certifies-over-a-box-past-five-gigabytes.md`.
            let image = crate::Pcurve::iso_row(T::zero(), (T::zero(), T::one()), ends);
            let row = |chart: &geom::NurbsSurface<T>| {
                PosedRow::of(chart, &image, ends, band()).unwrap().unwrap()
            };
            let (plus, minus) = (row(&plus), row(&minus));
            let along = EdgeSpans::of(&edge, ends).unwrap();
            let cover = net_pieces(&along, &plus, Partner::Row(&minus), ends, band());
            let arm = geom_core::test_support::fixture_lever(T::one());
            let arms = ContactArms {
                crossing: LazyArm::known(arm),
                touching: crate::ReachBounds::exact(arm),
            };
            cover.and_then(|cover| decide_cover(cover, arms, None, band()))
        };
        let ((touch, cross), _) = geom_core::sym::with_session(budget, || {
            (read([0.3, -1.0, 0.0]), read([0.0, 0.0, 1.0]))
        });
        assert!(touching(&touch), "{touch:?}");
        assert!(crossing(&cross), "{cross:?}");
    }

    /// **An edge that runs on past its row is certified on no wall of it**,
    /// so the reader is never handed one: a row two metres long, read along
    /// an edge of three.
    #[test]
    fn an_edge_past_its_row_has_no_certified_image() {
        let strip = Strip::along(&[0.0, 1.0, 2.0], [0.0, 1.0, 0.0]);
        let wall = strip.surface::<f64>();
        let edge = line([0.0; 3], [1.0, 0.0, 0.0]);
        let held = |to: f64| {
            let image = strip.image((0.0, to));
            crate::PcurveCache::certify(image, 0.0, to, &edge, &wall, band()).is_ok()
        };
        assert!(held(2.0));
        assert!(!held(3.0));
    }

    /// **Every span inside the edge is read, and one that runs on past its
    /// end is not where the edge holds no more than the band of it**: walls
    /// on `[0, 1, 2]`, or with a span shorter than the band at the edge's
    /// end or in its middle, read along edges ending beside a knot, each
    /// stretch by its ends. A wall can climb over the shortest span. Red
    /// where a short span is passed over, or a rounding of the next one read.
    #[test]
    fn a_span_inside_the_edge_is_never_passed_over() {
        let e = band().zero();
        let ends = |rows: [&[f64]; 2], (t0, t1): (f64, f64)| -> Vec<(f64, f64)> {
            let edge = EdgeSpans::of(&line([0.0; 3], [1.0, 0.0, 0.0]), (t0, t1)).unwrap();
            let rows = rows.map(|knots| {
                let strip = Strip::along(knots, [0.0, 1.0, 0.0]);
                let Surface::Nurbs(chart) = strip.surface::<f64>() else {
                    unreachable!("a strip is a spline")
                };
                PosedRow::of(&chart, &strip.image((t0, t1)), (t0, t1), band())
                    .unwrap()
                    .unwrap()
            });
            stretches(&edge, &[&rows[0], &rows[1]], (t0, t1), band())
                .unwrap()
                .iter()
                .map(|s| s.ends)
                .collect()
        };
        let three: &[f64] = &[0.0, 1.0, 2.0];
        assert_eq!(ends([three; 2], (0.0, 2.0)), [(0.0, 1.0), (1.0, 2.0)]);
        // Half the band past the knot is the next span's sliver; twenty
        // bands past it are read.
        assert_eq!(ends([three; 2], (0.0, 1.0 + 0.5 * e)).len(), 1);
        assert_eq!(ends([three; 2], (1.0 - 0.5 * e, 2.0)).len(), 1);
        let past = 1.0 + 20.0 * e;
        assert_eq!(ends([three; 2], (0.0, past)), [(0.0, 1.0), (1.0, past)]);
        // Spans of half the band, whole inside the edge.
        let short_last: &[f64] = &[0.0, 1.0, 1.0 + 0.5 * e];
        assert_eq!(ends([short_last; 2], (0.0, 1.0 + 0.5 * e)).len(), 2);
        let short_middle: &[f64] = &[0.0, 1.0, 1.0 + 0.5 * e, 2.0];
        assert_eq!(ends([short_middle; 2], (0.0, 2.0)).len(), 3);
        // Two walls' breakpoints within the band are one cut, and apart two.
        assert_eq!(
            ends([three, &[0.0, 1.0 + 0.5 * e, 2.0]], (0.0, 2.0)).len(),
            2
        );
        assert_eq!(ends([three, &[0.0, 1.5, 2.0]], (0.0, 2.0)).len(), 3);
    }
    // ----- REVIEW ROWS, PR 10036 at af65e83498 (branch review/wall-edge-1,
    // NEVER MERGE as is: for the implementer to take in). The differential
    // row also reads each pair with its walls swapped and mirrored along the
    // edge, and holds the three readings to one class and sign. -----

    /// A wall for the review probe: along `x` on its own knots and degree,
    /// `q` across, each column stepping off the edge in one direction about
    /// it (`phi`), by its own length and skew; the whole column moved by a
    /// ripple within the band; posed.
    #[derive(Clone, Debug)]
    struct Probe {
        degree: usize,
        knots: Vec<f64>,
        x: Vec<f64>,
        w0: Vec<f64>,
        w1: Vec<f64>,
        q: usize,
        len: Vec<f64>,
        skew: Vec<f64>,
        ripple: Vec<[f64; 3]>,
        curl: Vec<f64>,
        pose: [bool; 3],
    }

    impl Probe {
        fn chart<T: Decide>(&self, phi: f64, rippled: bool) -> geom::NurbsSurface<T> {
            let runs = |knots: &[f64], degree: usize| {
                let n = knots.len() - 1;
                let run = |(i, &k): (usize, &f64)| {
                    let times = if i == 0 || i == n { degree + 1 } else { 1 };
                    (c(k), core::num::NonZeroUsize::new(times).unwrap())
                };
                geom_core::spline::Knots::new(knots.iter().enumerate().map(run).collect(), degree)
                    .unwrap()
            };
            let (cs, sn) = (phi.cos(), phi.sin());
            let mut control = Vec::new();
            let mut weights = Vec::new();
            for i in 0..self.x.len() {
                let d = if rippled { self.ripple[i] } else { [0.0; 3] };
                for j in 0..=self.q {
                    let r = j as f64 * self.len[i];
                    // rows past the first curl the wall, which no D reads
                    let up = if j >= 2 {
                        self.curl[i] * (j - 1) as f64
                    } else {
                        0.0
                    };
                    control.push(p([
                        self.x[i] + d[0] + self.skew[i] * j as f64,
                        3.0 + d[1] + r * cs - up * sn,
                        2.0 + d[2] + r * sn + up * cs,
                    ]));
                    weights.push(c(match j {
                        0 => self.w0[i],
                        1 => self.w1[i],
                        _ => 1.0,
                    }));
                }
            }
            let chart = geom::NurbsSurface::new(
                runs(&self.knots, self.degree),
                runs(&[0.0, 1.0], self.q),
                control,
                weights,
            )
            .unwrap();
            let chart = if self.pose[0] {
                chart.reversed_u()
            } else {
                chart
            };
            let chart = if self.pose[1] {
                chart.reversed_v()
            } else {
                chart
            };
            if self.pose[2] {
                chart.transposed()
            } else {
                chart
            }
        }

        /// The image of the edge whose parameter is the row's own `u`.
        fn image<T: Decide>(&self, (a, b): (f64, f64)) -> crate::Pcurve<T> {
            let way = if self.pose[0] { -1.0 } else { 1.0 };
            let along = (c(way * a), c(way * b));
            if self.pose[2] {
                crate::Pcurve::iso_column(T::zero(), along, (c(a), c(b)))
            } else {
                crate::Pcurve::iso_row(T::zero(), along, (c(a), c(b)))
            }
        }

        fn normal(&self, phi: f64, u: f64) -> Vec3<f64> {
            let chart = self.chart::<f64>(phi, false);
            let way = if self.pose[0] { -1.0 } else { 1.0 };
            let j = if self.pose[2] {
                chart.ders(0.0, way * u)
            } else {
                chart.ders(way * u, 0.0)
            };
            j.du.cross(j.dv).normalize()
        }
    }

    fn probe_drawn(
        rng: &mut test_utils::fuzz::Rng,
        base: &Probe,
        e: f64,
        own_knots: bool,
    ) -> Probe {
        // The same curve as `base`'s row: its net, or (unweighted, degree 1,
        // evenly run) one on knots of its own.
        let n = base.x.len();
        let scale = rng.log_uniform(0.3, 3.0);
        let (degree, knots, x, w0) = if own_knots {
            let to = *base.knots.last().unwrap();
            let mut k = vec![0.0];
            for _ in 0..rng.below(5) {
                k.push(rng.range(0.0, to));
            }
            if rng.below(2) == 0 {
                // a breakpoint beside one of the other wall's
                let near = base.knots[rng.below(base.knots.len())];
                k.push(
                    (near + rng.log_uniform(0.05 * e, 30.0 * e) * [1.0, -1.0][rng.below(2)])
                        .clamp(0.0, to),
                );
            }
            k.push(to);
            k.sort_by(f64::total_cmp);
            k.dedup();
            (1, k.clone(), k.clone(), vec![1.0; k.len()])
        } else {
            (
                base.degree,
                base.knots.clone(),
                base.x.clone(),
                base.w0.iter().map(|w| w * scale).collect(),
            )
        };
        let n = if own_knots { x.len() } else { n };
        let weighted = rng.below(2) == 0;
        Probe {
            degree,
            knots,
            x,
            w0,
            w1: (0..n)
                .map(|_| {
                    if weighted {
                        rng.log_uniform(0.3, 3.0)
                    } else {
                        1.0
                    }
                })
                .collect(),
            q: 1 + rng.below(3),
            len: (0..n).map(|_| rng.log_uniform(0.2, 2.0)).collect(),
            skew: (0..n).map(|_| rng.range(-1.0, 1.0)).collect(),
            ripple: (0..n)
                .map(|_| core::array::from_fn(|_| rng.range(-0.3 * e, 0.3 * e)))
                .collect(),
            curl: (0..n).map(|_| rng.range(-0.5, 0.5)).collect(),
            pose: core::array::from_fn(|_| rng.below(2) == 0),
        }
    }

    fn probe_base(rng: &mut test_utils::fuzz::Rng, e: f64, plain: bool) -> Probe {
        let size = |rng: &mut test_utils::fuzz::Rng| match rng.below(3) {
            0 => rng.log_uniform(100.0 * e, 1e5 * e),
            _ => rng.log_uniform(1e-2, 1.0),
        };
        let (degree, spans) = if plain {
            (1, 1 + rng.below(4))
        } else {
            (1 + rng.below(3), 1 + rng.below(4))
        };
        let mut knots = vec![0.0];
        for _ in 0..spans {
            knots.push(knots[knots.len() - 1] + size(rng));
        }
        let x = if plain {
            knots.clone()
        } else {
            let mut x = vec![0.0];
            for _ in 0..spans + degree - 1 {
                x.push(x[x.len() - 1] + size(rng));
            }
            x
        };
        let n = x.len();
        let weighted = !plain && rng.below(2) == 0;
        Probe {
            degree,
            knots,
            x,
            w0: (0..n)
                .map(|_| {
                    if weighted {
                        rng.log_uniform(0.3, 3.0)
                    } else {
                        1.0
                    }
                })
                .collect(),
            w1: vec![1.0; n],
            q: 1,
            len: vec![1.0; n],
            skew: vec![0.0; n],
            ripple: vec![[0.0; 3]; n],
            curl: vec![0.0; n],
            pose: [false; 3],
        }
    }

    /// REVIEW ROW: a right-angle crease and a flat join, one wall with a
    /// knot span `k` bands long at the end of the edge, read their class
    /// however long that span is. At 000d9b5ae3 two to nine bands were unread
    /// (`contact_row_span`).
    #[test]
    fn review_probe_a_knot_a_few_bands_from_the_edges_end() {
        let e = band().zero();
        for k in [0.5, 2.0, 5.0, 9.0, 20.0, 200.0] {
            for (what, step) in [("crease", [0.0, 0.0, 1.0]), ("flat", [0.0, -1.0, 0.0])] {
                let pair = [
                    Strip::along(&[0.0, 0.5, 1.0], [0.0, 1.0, 0.0]),
                    Strip::along(&[0.0, k * e, 1.0], step),
                ];
                let got = read_strips::<f64>(&pair, &line([0.0; 3], [1.0, 0.0, 0.0]), (0.0, 1.0));
                // Measured at the frozen head, ε 1e-9: decided at half a band
                // and from twenty, and no class from two bands to nine, where
                // the length of the end span is in band (`CONTACT_ROW_SPAN`).
                match (&got, what) {
                    (Ok(Contact::Crossing(_)), "crease") | (Ok(Contact::Touching), "flat") => {}
                    _ => panic!("{k} bands, {what}: {got:?}"),
                }
            }
        }
    }

    /// REVIEW ROW: an edge shorter than the band, one wall with a knot in
    /// its middle, flat on one span and square on the other, read both ways.
    #[test]
    fn review_probe_an_edge_within_the_band_read_both_ways() {
        let e = band().zero();
        for len in [0.5, 0.9, 3.0, 12.0] {
            let l = len * e;
            for flip in [false, true] {
                let mut a = Strip::along(&[0.0, 0.5 * l, l], [0.0, -1.0, 0.0]);
                // square over one half: the far control point steps up
                let far = if flip { 0 } else { 2 };
                a.steps[far] = [0.0, 0.0, 1.0];
                let pair = [Strip::along(&[0.0, l], [0.0, 1.0, 0.0]), a];
                let edge = line([0.0; 3], [1.0, 0.0, 0.0]);
                let ends = (0.0, l);
                let (sp, sm) = (pair[0].surface::<f64>(), pair[1].surface::<f64>());
                let held = |s: &Strip, f: &Surface<f64>| {
                    crate::PcurveCache::certify(s.image(ends), ends.0, ends.1, &edge, f, band())
                };
                let said = match (held(&pair[0], &sp), held(&pair[1], &sm)) {
                    (Ok(hp), Ok(hm)) => {
                        let arm = geom_core::test_support::fixture_lever(1.0);
                        let got = contact_over(
                            [(&sp, Some(&hp)), (&sm, Some(&hm))],
                            &edge,
                            ends,
                            ContactArms {
                                crossing: LazyArm::known(arm),
                                touching: crate::ReachBounds::exact(arm),
                            },
                            band(),
                        );
                        match got {
                            Some(Ok(Contact::Crossing(_))) => "crossing".to_owned(),
                            Some(Ok(Contact::Touching)) => "touching".to_owned(),
                            Some(Ok(o)) => format!("{o:?}"),
                            Some(Err(c)) => format!("none: {:?}", c.predicate),
                            None => "unreached".to_owned(),
                        }
                    }
                    (a, b) => format!(
                        "unheld: {:?} {:?}",
                        a.err()
                            .map(|e| format!("{e:?}").chars().take(60).collect::<String>()),
                        b.err()
                            .map(|e| format!("{e:?}").chars().take(60).collect::<String>())
                    ),
                };
                // Measured at af65e83498: an edge within the band, or in it,
                // has no certified image, and one of twelve bands that is flat
                // on one half and square on the other has no class either way
                // round. Neither way round is ever a class.
                assert!(
                    said.starts_with("unheld") || said.starts_with("none"),
                    "{len} bands, flip {flip}: {said}"
                );
            }
        }
    }

    /// REVIEW ROW: two walls whose copies of the edge differ (weights,
    /// knots, pose, a ripple within the band) read the class their leave
    /// directions have, at f64 and at Interval.
    #[test]
    fn review_probe_two_copies_read_the_class_of_their_leave_directions() {
        fn read<T: Decide>(
            base: &Probe,
            walls: &[Probe; 2],
            phis: [f64; 2],
            span: (f64, f64),
        ) -> Option<Result<Contact<T>, Indeterminate>> {
            // The edge is the base row's own curve.
            let chart = base.chart::<T>(0.0, false);
            let nv = 2;
            let curve = geom::NurbsCurve3::new(
                chart.knot_values_u().clone(),
                chart.control().iter().step_by(nv).copied().collect(),
                chart.weights().iter().step_by(nv).copied().collect(),
            )
            .unwrap();
            let plain =
                base.degree == 1 && base.x == base.knots && base.w0.iter().all(|&w| w == 1.0);
            let carrier = if plain {
                Curve3::line(p([0.0, 3.0, 2.0]), geom_core::UnitVec3::exact_x())
            } else {
                Curve3::Nurbs(std::sync::Arc::new(curve))
            };
            let ends = (c(span.0), c(span.1));
            let faces = [0, 1]
                .map(|k| Surface::Nurbs(std::sync::Arc::new(walls[k].chart::<T>(phis[k], true))));
            let held = |k: usize| {
                crate::PcurveCache::certify(
                    walls[k].image(span),
                    ends.0,
                    ends.1,
                    &carrier,
                    &faces[k],
                    band(),
                )
                .ok()
            };
            let (hp, hm) = (held(0)?, held(1)?);
            let arm = geom_core::test_support::fixture_lever(T::one());
            contact_over(
                [(&faces[0], Some(&hp)), (&faces[1], Some(&hm))],
                &carrier,
                ends,
                ContactArms {
                    crossing: LazyArm::known(arm),
                    touching: crate::ReachBounds::exact(arm),
                },
                band(),
            )
        }
        let e = band().zero();
        let esc = band().escalate();
        let mut rng = test_utils::fuzz::start("review_probe_two_copies");
        let (mut held, mut unheld, mut none) = (0, 0, 0);
        let mut tally = std::collections::BTreeMap::<(String, String), usize>::new();
        let mut wrong = Vec::new();
        let mut order: Vec<String> = Vec::new();
        let rounds = test_utils::fuzz::scaled(800);
        for round in 0..rounds {
            let own_knots = rng.below(2) == 0;
            let base = probe_base(&mut rng, e, own_knots);
            let first_own = own_knots && rng.below(2) == 0;
            let walls = [
                probe_drawn(&mut rng, &base, e, first_own),
                probe_drawn(&mut rng, &base, e, own_knots),
            ];
            let to = *base.knots.last().unwrap();
            let span = (0.0, to);
            // The lean of the minus wall off the plus wall's plane.
            let (kind, theta) = match rng.below(8) {
                0 => ("touch", 0.0),
                1 => ("touch", rng.range(-0.2, 0.2) * e),
                2 => (
                    "cross",
                    [1.0, -1.0][rng.below(2)] * rng.log_uniform(8.0 * esc, 1e-3),
                ),
                3 => (
                    "cross",
                    [1.0, -1.0][rng.below(2)] * rng.log_uniform(1e-3, 3.0),
                ),
                4 => (
                    "cross",
                    [1.0, -1.0][rng.below(2)]
                        * (core::f64::consts::PI - rng.log_uniform(8.0 * esc, 0.5)),
                ),
                5 => (
                    "near",
                    [1.0, -1.0][rng.below(2)] * rng.log_uniform(0.3 * e, 8.0 * esc),
                ),
                _ => ("cross", [1.0, -1.0][rng.below(2)] * rng.range(0.1, 3.0)),
            };
            let phis = [
                core::f64::consts::FRAC_PI_2,
                -core::f64::consts::FRAC_PI_2 + theta,
            ];
            // The truth: the unrippled walls' own normals about the edge.
            let u = 0.37 * to;
            let [m, n] = [0, 1].map(|k| walls[k].normal(phis[k], u));
            let along = Vec3::new(1.0, 0.0, 0.0) * (span.1 - span.0).signum();
            let sine = m.cross(n).dot(along);
            // Either wall first, and the pair mirrored along the edge: one
            // class and sign (a swap turns the sign, a mirror keeps it).
            {
                let kind_of = |r: Option<Result<Contact<f64>, Indeterminate>>| match r {
                    Some(Ok(Contact::Crossing(k))) => format!("crossing {:?}", k.sign),
                    Some(Ok(Contact::Touching)) => "touching".to_owned(),
                    Some(Ok(_)) | Some(Err(_)) => "none".to_owned(),
                    None => "unheld".to_owned(),
                };
                let turn = |s: String| match s.as_str() {
                    "crossing Positive" => "crossing Negative".to_owned(),
                    "crossing Negative" => "crossing Positive".to_owned(),
                    _ => s,
                };
                let first = kind_of(read::<f64>(&base, &walls, phis, span));
                let swapped = [walls[1].clone(), walls[0].clone()];
                let second = turn(kind_of(read::<f64>(
                    &base,
                    &swapped,
                    [phis[1], phis[0]],
                    span,
                )));
                let mirror = |w: &Probe| {
                    let rev = |v: &Vec<f64>| v.iter().rev().copied().collect::<Vec<_>>();
                    Probe {
                        knots: w.knots.iter().rev().map(|k| to - k).collect(),
                        x: w.x
                            .iter()
                            .rev()
                            .map(|x| base.x[base.x.len() - 1] - x)
                            .collect(),
                        w0: rev(&w.w0),
                        w1: rev(&w.w1),
                        len: rev(&w.len),
                        skew: w.skew.iter().rev().map(|s| -s).collect(),
                        ripple: w.ripple.iter().rev().map(|d| [-d[0], d[1], d[2]]).collect(),
                        curl: rev(&w.curl),
                        ..w.clone()
                    }
                };
                let mirrored = [mirror(&walls[0]), mirror(&walls[1])];
                let third = kind_of(read::<f64>(&mirror(&base), &mirrored, phis, span));
                if first != second || first != third {
                    order.push(format!("round {round} {kind} theta {theta:e}: {first} / swapped {second} / mirrored {third}\n  base {base:?}\n  walls {walls:?}"));
                }
            }
            for scalar in ["f64", "Interval"] {
                let got: Option<Result<(bool, Option<NonzeroSign>), String>> = match scalar {
                    "f64" => read::<f64>(&base, &walls, phis, span).map(|r| match r {
                        Ok(Contact::Crossing(k)) => Ok((true, Some(k.sign))),
                        Ok(Contact::Touching) => Ok((false, None)),
                        Ok(other) => Err(format!("{other:?}")),
                        Err(cause) => Err(format!("{:?}", cause.predicate)),
                    }),
                    _ => read::<Interval>(&base, &walls, phis, span).map(|r| match r {
                        Ok(Contact::Crossing(k)) => Ok((true, Some(k.sign))),
                        Ok(Contact::Touching) => Ok((false, None)),
                        Ok(other) => Err(format!("{other:?}")),
                        Err(cause) => Err(format!("{:?}", cause.predicate)),
                    }),
                };
                let Some(got) = got else {
                    if scalar == "f64" {
                        unheld += 1;
                    }
                    none += 1;
                    continue;
                };
                if scalar == "f64" {
                    held += 1;
                }
                let said = match &got {
                    Ok((true, _)) => "crossing".to_owned(),
                    Ok((false, _)) => "touching".to_owned(),
                    Err(why) => format!("none: {}", why.chars().take(48).collect::<String>()),
                };
                *tally.entry((format!("{scalar} {kind}"), said)).or_default() += 1;
                let bad = match (&got, kind) {
                    (Ok((true, _)), "touch") => true,
                    (Ok((false, _)), "cross") => true,
                    (Ok((true, Some(sign))), "cross" | "near") => {
                        (*sign == NonzeroSign::Positive) != (sine > 0.0)
                    }
                    (Ok((false, _)), "near") => sine.abs() > 1.01 * esc,
                    _ => false,
                };
                if bad {
                    wrong.push(format!(
                        "round {round} {scalar} {kind} theta {theta:e} sine {sine:e}: {got:?}\n  span {span:?}\n  base {base:?}\n  walls {walls:?}"
                    ));
                }
            }
        }
        println!("held {held}, unheld {unheld}, none {none}");
        assert!(
            order.is_empty(),
            "{} pairs turn on the order or the direction:\n{}",
            order.len(),
            order[..order.len().min(3)].join("\n")
        );
        for ((what, said), count) in &tally {
            println!("{what:>18} -> {said}: {count}");
        }
        assert!(
            wrong.is_empty(),
            "{} wrong:\n{}",
            wrong.len(),
            wrong[..wrong.len().min(4)].join("\n")
        );
    }
}
