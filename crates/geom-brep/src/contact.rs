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
//! condition: it is proven only where the faces' normals are compared at
//! points both faces hold exactly, so that
//!
//! `w = (N₊ × N₋)·C′`
//!
//! vanishes identically on an exact tangency, and an enclosure of it
//! decides. With the carrier on both faces, `N₊ × N₋` lies along `C′`,
//! so `w / (|N₊|·|N₋|·|C′|)` is the dihedral's sine: its sign is the
//! crease's, and its magnitude is what D1's band reads at a point. The
//! two means that hold such points, chosen by the geometry and never by
//! the class the stations read:
//!
//! - **Two analytic faces along a line or a conic** ([`conic_cover`]):
//!   each face's polynomial gradient composed with the carrier, written
//!   in the tangent half-angle `s = tan(φ/2)` of the conic's own angle
//!   (the parameter itself on a line), is a polynomial in `s`, so `w` is
//!   a trigonometric polynomial of known degree in the angle (at most 7
//!   for two tori). Its Bernstein form over a piece of the edge bounds it
//!   there.
//! - **A row of both faces' spline charts** ([`net_cover`]): the edge is
//!   one side of each chart's domain, and the two nets hold that row as
//!   one homogeneous net. `det(B′, D₊, D₋)`, `B` the row and each `D`
//!   that chart's derivative across it, is a B-spline whose Bernstein
//!   coefficients on each knot span bound it.
//!
//! The cover is read piece by piece ([`decide_cover`]): a piece whose
//! sine is decided off zero is a crossing of that sign, one whose sine
//! is decided within the band touches, and one in between is halved.
//! Pieces that decide differently bracket a point where the contact turns
//! (D1's mixed edge), named by the cover's own points ([`CoverPoint`]).

use geom_core::{Band, Decide, Indeterminate, Lever, Margin, NonzeroSign, Real, Vec3};

use geom::{Curve3, Surface};

/// The name each piece's crossing is decided under: the sine bounded off
/// zero, levered over the edge's least arm.
pub const CONTACT_CROSSING: &str = "contact_crossing";

/// The name each piece's touch is decided under: the sine bounded within
/// the band, levered over the edge's greatest arm.
pub const CONTACT_TOUCH: &str = "contact_touch";

/// How many times the cover halves a piece it cannot decide.
const DEPTH: u8 = 10;

/// How many pieces the cover reads in all before it stops halving.
const READS: usize = 512;

/// How many pieces a conic's span is cut into first: a whole turn's
/// eighths, so each piece's half-angle stays within `tan(π/16)`.
const CONIC_PIECES: u32 = 8;

/// **A point of the reader's cover of an edge**: the cover's first cut
/// `piece` (a conic span's eighth, a shared row's knot span within the
/// edge, a line's whole span), at the fraction `num / 2^depth` along it.
/// On a shared row a piece's ends are its knots.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoverPoint {
    /// The first cut's index, in the edge's own order.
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

/// What the reader decided of the contact along the whole edge.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Contact<T> {
    /// The faces cross along all of it: `w` is of this sign throughout,
    /// in the faces' chart normals and the carrier's direction.
    Crossing(NonzeroSign),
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
}

/// The levers the cover decides each piece over: a crossing at the edge's
/// least arm, a touch at its greatest, so neither is decided at an arm
/// the edge does not reach.
#[derive(Clone, Copy, Debug)]
pub(crate) struct ContactArms<T> {
    /// The arm a crossing is decided over.
    pub(crate) crossing: Lever<T>,
    /// The arm a touch is decided over.
    pub(crate) touching: Lever<T>,
}

// ---------------------------------------------------------------------
// Bernstein forms
// ---------------------------------------------------------------------

/// A polynomial in Bernstein form over a piece, `x ∈ [0, 1]`.
#[derive(Clone, Debug)]
pub(crate) struct Bern<T>(Vec<T>);

/// `C(n, k)` at `T`, an exact integer for every degree this module forms.
fn binomial<T: Real>(n: usize, k: usize) -> T {
    let k = k.min(n - k);
    let c = (0..k).fold(1_u64, |c, i| c * (n - i) as u64 / (i as u64 + 1));
    T::integer(c)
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
    fn elevated(&self, n: usize) -> Self {
        let mut c = self.0.clone();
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
            c = next;
        }
        Self(c)
    }

    fn zip(&self, o: &Self, f: impl Fn(T, T) -> T) -> Self {
        let n = self.degree().max(o.degree());
        let (a, b) = (self.elevated(n), o.elevated(n));
        Self(a.0.iter().zip(&b.0).map(|(&x, &y)| f(x, y)).collect())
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

    /// The product, of degree the sum of the two.
    pub(crate) fn times(&self, o: &Self) -> Self {
        let (m, n) = (self.degree(), o.degree());
        let mut out = vec![T::zero(); m + n + 1];
        for (i, &a) in self.0.iter().enumerate() {
            for (j, &b) in o.0.iter().enumerate() {
                let w = binomial::<T>(m, i) * binomial::<T>(n, j);
                out[i + j] = out[i + j] + a * b * w;
            }
        }
        for (k, c) in out.iter_mut().enumerate() {
            *c = *c / binomial::<T>(m + n, k);
        }
        Self(out)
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
pub(crate) fn bvec_times<T: Real>(a: &BVec<T>, b: &Bern<T>) -> BVec<T> {
    core::array::from_fn(|k| a[k].times(b))
}

pub(crate) fn bvec_dot<T: Real>(a: &BVec<T>, b: &BVec<T>) -> Bern<T> {
    a[0].times(&b[0])
        .plus(&a[1].times(&b[1]))
        .plus(&a[2].times(&b[2]))
}

pub(crate) fn bvec_cross<T: Real>(a: &BVec<T>, b: &BVec<T>) -> BVec<T> {
    [
        a[1].times(&b[2]).minus(&a[2].times(&b[1])),
        a[2].times(&b[0]).minus(&a[0].times(&b[2])),
        a[0].times(&b[1]).minus(&a[1].times(&b[0])),
    ]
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
}

impl<T: Real> Piece<T> {
    /// A first cut `origin` of the cover, mapped to the carrier by `map`.
    pub(crate) fn first(
        origin: u32,
        map: ParamMap<T>,
        sine: Bern<T>,
        up: Vec<Bern<T>>,
        down: Vec<Bern<T>>,
    ) -> Self {
        Self {
            origin,
            num: 0,
            depth: 0,
            map,
            sine,
            up,
            down,
        }
    }

    fn halves(&self) -> [Self; 2] {
        let (s0, s1) = self.sine.halves();
        let split =
            |f: &[Bern<T>]| -> (Vec<Bern<T>>, Vec<Bern<T>>) { f.iter().map(Bern::halves).unzip() };
        let (u0, u1) = split(&self.up);
        let (d0, d1) = split(&self.down);
        let half = |num, sine, up, down| Self {
            origin: self.origin,
            num,
            depth: self.depth + 1,
            map: self.map,
            sine,
            up,
            down,
        };
        [
            half(2 * self.num, s0, u0, d0),
            half(2 * self.num + 1, s1, u1, d1),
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

    /// Its place in the edge's order.
    fn key(&self) -> (u32, u64) {
        (
            self.origin,
            u64::from(self.num) << (u32::from(DEPTH) - u32::from(self.depth)),
        )
    }
}

/// One piece's reading.
#[derive(Clone, Copy, Debug)]
enum PieceRead {
    Crossing(NonzeroSign),
    Touching,
    Undecided(Indeterminate),
}

impl PieceRead {
    fn same(self, other: Self) -> bool {
        matches!(
            (self, other),
            (Self::Touching, Self::Touching)
                | (
                    Self::Crossing(NonzeroSign::Positive),
                    Self::Crossing(NonzeroSign::Positive)
                )
                | (
                    Self::Crossing(NonzeroSign::Negative),
                    Self::Crossing(NonzeroSign::Negative)
                )
        )
    }
}

/// A piece's sine bounded from below where it is of one sign (`sign`), and
/// in magnitude from above.
fn sine_bounds<T: Real>(p: &Piece<T>) -> (T, T, T) {
    let zero = T::zero();
    let product = |f: &[Bern<T>]| {
        f.iter().fold((T::one(), T::one()), |(lo, hi), b| {
            let (l, h) = b.hull();
            (lo * l.max(zero), hi * h)
        })
    };
    let (lo, hi) = p.sine.hull();
    let (ulo, uhi) = product(&p.up);
    let (dlo, dhi) = product(&p.down);
    let least = (ulo / dhi).sqrt();
    let most = (uhi / dlo).sqrt();
    (lo * least, -(hi * least), lo.abs().max(hi.abs()) * most)
}

/// **One piece's class**: a crossing where its sine is decided off zero
/// at the crossing arm, a touch where it is decided within the band at
/// the touching arm, else undecided with the touch's escalation.
fn classify<T: Decide>(p: &Piece<T>, arms: ContactArms<T>, band: Band) -> PieceRead {
    let (positive, negative, magnitude) = sine_bounds(p);
    let crossing = |x: T| {
        crate::dihedral::decide_positive(CONTACT_CROSSING, Margin::levered(x, arms.crossing), band)
    };
    if crossing(positive).is_ok() {
        return PieceRead::Crossing(NonzeroSign::Positive);
    }
    if crossing(negative).is_ok() {
        return PieceRead::Crossing(NonzeroSign::Negative);
    }
    match crate::dihedral::decide_magnitude(
        CONTACT_TOUCH,
        Margin::levered(magnitude, arms.touching),
        band,
    ) {
        Ok(geom_core::k_stats::Magnitude::Zero) => PieceRead::Touching,
        Ok(geom_core::k_stats::Magnitude::Positive) => {
            PieceRead::Undecided(crate::dihedral_side::unread(CONTACT_CROSSING, band))
        }
        Err(cause) => PieceRead::Undecided(cause),
    }
}

/// Records, in the caller's frame, the one decision that read `p` as
/// `got`: its crossing's, or its touch's.
fn record<T: Decide>(p: &Piece<T>, got: PieceRead, arms: ContactArms<T>, band: Band) {
    let (positive, negative, magnitude) = sine_bounds(p);
    let crossing = |x: T| {
        crate::dihedral::decide_positive(CONTACT_CROSSING, Margin::levered(x, arms.crossing), band)
    };
    // Each decision is the piece's reading again, already taken detached:
    // recorded here, its outcome is that reading's.
    let _recorded = match got {
        PieceRead::Crossing(NonzeroSign::Positive) => crossing(positive).is_ok(),
        PieceRead::Crossing(NonzeroSign::Negative) => crossing(negative).is_ok(),
        PieceRead::Touching | PieceRead::Undecided(_) => crate::dihedral::decide_magnitude(
            CONTACT_TOUCH,
            Margin::levered(magnitude, arms.touching),
            band,
        )
        .is_ok(),
    };
}

/// **The contact over a cover** (module docs): every first cut read,
/// each piece that decides nothing halved up to [`DEPTH`] times within
/// [`READS`] reads in all. Pieces are explored with their decisions
/// detached; the verdict's own decisions are then recorded: the least
/// crossing's or the greatest touch's margin over the whole cover, or
/// the two pieces that disagree.
///
/// # Errors
///
/// The escalation of the first piece left undecided, where no two
/// decided pieces disagree.
pub(crate) fn decide_cover<T: Decide>(
    first: Vec<Piece<T>>,
    arms: ContactArms<T>,
    band: Band,
) -> Result<Contact<T>, Indeterminate> {
    let mut queue: std::collections::VecDeque<Piece<T>> = first.into();
    let mut read: Vec<(Piece<T>, PieceRead)> = Vec::new();
    let mut spent = 0;
    while let Some(piece) = queue.pop_front() {
        spent += 1;
        let (got, _) = geom_core::k_stats::detached(|| classify(&piece, arms, band));
        match got {
            PieceRead::Undecided(_) if piece.depth < DEPTH && spent + queue.len() < READS => {
                queue.extend(piece.halves());
            }
            got => read.push((piece, got)),
        }
    }
    read.sort_by_key(|(p, _)| p.key());
    let decided: Vec<usize> = (0..read.len())
        .filter(|&k| !matches!(read[k].1, PieceRead::Undecided(_)))
        .collect();
    if let Some(w) = decided
        .windows(2)
        .find(|w| !read[w[0]].1.same(read[w[1]].1))
    {
        let (a, b) = (&read[w[0]].0, &read[w[1]].0);
        record(a, read[w[0]].1, arms, band);
        record(b, read[w[1]].1, arms, band);
        let sign = matches!(
            (read[w[0]].1, read[w[1]].1),
            (PieceRead::Crossing(_), PieceRead::Crossing(_))
        );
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
        record(piece, got, arms, band);
        let PieceRead::Undecided(cause) = got else {
            unreachable!("the piece found is undecided")
        };
        return Err(cause);
    }
    let Some((_, verdict)) = read.first() else {
        return Err(crate::dihedral_side::unread(CONTACT_TOUCH, band));
    };
    match *verdict {
        PieceRead::Crossing(sign) => {
            let least = read
                .iter()
                .map(|(p, _)| {
                    let (positive, negative, _) = sine_bounds(p);
                    match sign {
                        NonzeroSign::Positive => positive,
                        NonzeroSign::Negative => negative,
                    }
                })
                .reduce(T::min)
                .unwrap_or_else(T::zero);
            crate::dihedral::decide_positive(
                CONTACT_CROSSING,
                Margin::levered(least, arms.crossing),
                band,
            )?;
            Ok(Contact::Crossing(sign))
        }
        PieceRead::Touching => {
            let most = read
                .iter()
                .map(|(p, _)| sine_bounds(p).2)
                .reduce(T::max)
                .unwrap_or_else(T::zero);
            match crate::dihedral::decide_magnitude(
                CONTACT_TOUCH,
                Margin::levered(most, arms.touching),
                band,
            )? {
                geom_core::k_stats::Magnitude::Zero => Ok(Contact::Touching),
                geom_core::k_stats::Magnitude::Positive => {
                    Err(crate::dihedral_side::unread(CONTACT_TOUCH, band))
                }
            }
        }
        PieceRead::Undecided(cause) => Err(cause),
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
/// chord (a positive multiple of its tangent).
fn line_piece<T: Decide>(carrier: &Curve3<T>, (t0, t1): (T, T)) -> Homogeneous<T> {
    let (p0, p1) = (carrier.eval(t0), carrier.eval(t1));
    Homogeneous {
        x: [
            Bern::line(p0.x, p1.x),
            Bern::line(p0.y, p1.y),
            Bern::line(p0.z, p1.z),
        ],
        q: Bern::constant(T::one()),
        d: bvec_const(p1 - p0),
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
    let s2 = s.times(&s);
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
/// a power of `q`: a positive multiple of the face's implicit gradient
/// ([`crate::implicit::implicit_gradient`]) at every point of the face
/// where that is defined, so it reads the same normal as the stations.
/// A plane's normal; `p − c` on a sphere; the radial part `w` on a
/// cylinder; `cos²α·w − sin²α·h·a` on a cone (`h` the height over the
/// apex along the axis `a`), `ρ·cos α` times its unit normal; and on a
/// ring torus `∇F = 4(|p − c|² + R² − r²)(p − c) − 8R²·w`, `8ρRr` times
/// its unit normal. `None` for a spindle and a face with no implicit form.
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
                &w.map(|c| c.scaled(c_a * c_a)),
                &bvec_along(axis, &height.scaled(s_a * s_a)),
            )
        }
        Surface::Torus { frame, .. } => {
            let (major, minor) = surface.revolved_radii();
            let axis = frame.axis();
            let q = rel(frame.origin());
            let (w, _) = radial(&q, axis);
            let qq = h.q.times(&h.q);
            let k = bvec_dot(&q, &q).plus(&qq.scaled(major * major - minor * minor));
            bvec_minus(
                &bvec_times(&q, &k.scaled(T::integer(4_u32))),
                &bvec_times(&w, &qq.scaled(T::integer(8_u32) * major * major)),
            )
        }
        Surface::Spindle { .. } | Surface::Nurbs(_) | Surface::Approx(_) => return None,
    })
}

/// The piece's sine from the two gradients' numerators and the carrier's
/// derivative's: `w = (G₊ × G₋)·d`, over `|G₊|·|G₋|·|d|`; the powers of
/// `q` cancel.
fn gradient_piece<T: Decide>(
    origin: u32,
    map: ParamMap<T>,
    [plus, minus]: [&Surface<T>; 2],
    h: &Homogeneous<T>,
) -> Option<Piece<T>> {
    let (g1, g2) = (gradient(plus, h)?, gradient(minus, h)?);
    let sine = bvec_dot(&bvec_cross(&g1, &g2), &h.d);
    let down = vec![bvec_dot(&g1, &g1), bvec_dot(&g2, &g2), bvec_dot(&h.d, &h.d)];
    Some(Piece::first(origin, map, sine, Vec::new(), down))
}

/// **The cover of two analytic faces along a line or a conic carrier**
/// over `(t0, t1)` (module docs): a line's span whole, a conic's in
/// [`CONIC_PIECES`] equal cuts of its angle (a span of at most a turn).
/// `None` where a face has no polynomial gradient or the carrier is
/// neither.
pub(crate) fn conic_cover<T: Decide>(
    faces: [&Surface<T>; 2],
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
) -> Option<Vec<Piece<T>>> {
    if let Curve3::Line(_) = carrier {
        let h = line_piece(carrier, (t0, t1));
        return Some(vec![gradient_piece(
            0,
            ParamMap::Affine(t0, t1),
            faces,
            &h,
        )?]);
    }
    let conic = carrier.conic()?;
    let n = T::integer(CONIC_PIECES);
    (0..CONIC_PIECES)
        .map(|j| {
            let at = |k: u32| t0 + (t1 - t0) * (T::integer(k) / n);
            let (h, map) = conic_piece(conic, (at(j), at(j + 1)));
            gradient_piece(j, map, faces, &h)
        })
        .collect()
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
        )
    };
    analytic(faces[0])
        && analytic(faces[1])
        && matches!(
            carrier,
            Curve3::Line(_) | Curve3::Circle(_) | Curve3::Ellipse(_)
        )
}

// ---------------------------------------------------------------------
// A row of both faces' spline charts
// ---------------------------------------------------------------------

/// **One chart, posed so the shared row is its `v`-start**: the chart
/// transposed where the row runs along `v`, and its `v` reversed where
/// the row is the `v`-end, with how its chart normal `S_u × S_v` relates
/// to the original's at the same point (`flips`, each pose negating it).
struct Posed<T: Real> {
    chart: geom::NurbsSurface<T>,
    flips: bool,
}

impl<T: Decide> Posed<T> {
    fn of(chart: &geom::NurbsSurface<T>, image: &crate::Pcurve<T>) -> Option<Self> {
        use crate::ssi::{ChartAxis, ChartEnd};
        let side = crate::description::domain_side(chart, image)?;
        let (chart, transposed) = match side.fixed {
            ChartAxis::V => (chart.clone(), false),
            ChartAxis::U => (chart.transposed(), true),
        };
        let (chart, reversed) = match side.end {
            ChartEnd::Low => (chart, false),
            ChartEnd::High => (chart.reversed_v(), true),
        };
        Some(Self {
            chart,
            flips: transposed != reversed,
        })
    }

    /// The homogeneous control points `(w·P, w)` of net row `j` (`v`
    /// index), along `u`.
    fn row(&self, j: usize) -> Vec<[T; 4]> {
        let (nu, nv) = self.chart.control_counts();
        let (control, weights) = (self.chart.control(), self.chart.weights());
        (0..nu)
            .map(|i| {
                let (p, w) = (control[i * nv + j], weights[i * nv + j]);
                [p.x * w, p.y * w, p.z * w, w]
            })
            .collect()
    }

    /// Whether `other`'s `v`-start row is this one's, value for value:
    /// one `u` knot structure, its knots one up to a shift (a reversed
    /// chart's are negated), one row net and weights.
    fn same_row(&self, other: &Self) -> bool {
        let (a, b) = (self.chart.knot_values_u(), other.chart.knot_values_u());
        let same = |x: T, y: T| x.same_value(y);
        let (a0, b0) = (a.values()[0], b.values()[0]);
        a.structure() == b.structure()
            && a.values()
                .iter()
                .zip(b.values())
                .all(|(&x, &y)| same(x - a0, y - b0))
            && self
                .row(0)
                .iter()
                .zip(other.row(0))
                .all(|(p, q)| p.iter().zip(q).all(|(&x, y)| same(x, y)))
    }
}

/// **The Bézier control points of a B-spline over the span `k`**
/// (`[U_k, U_{k+1}]`, nonempty): the blossom at `U_k^{p−i} U_{k+1}^i`, read
/// by de Boor's recurrence with distinct arguments, so each point is a
/// combination of the net's at the knots' own values.
fn bezier_span<T: Real>(knots: &[T], p: usize, k: usize, net: &[[T; 4]]) -> Vec<[T; 4]> {
    (0..=p)
        .map(|i| {
            let args: Vec<T> = (0..p)
                .map(|r| if r < p - i { knots[k] } else { knots[k + 1] })
                .collect();
            let mut d: Vec<[T; 4]> = (0..=p).map(|j| net[k - p + j]).collect();
            for r in 1..=p {
                for j in (r..=p).rev() {
                    let at = k - p + j;
                    let (lo, hi) = (knots[at], knots[at + p + 1 - r]);
                    let alpha = (args[r - 1] - lo) / (hi - lo);
                    d[j] = core::array::from_fn(|c| d[j - 1][c] + (d[j][c] - d[j - 1][c]) * alpha);
                }
            }
            d[p]
        })
        .collect()
}

/// The span's homogeneous point and weight as Bernstein forms.
fn homogeneous_span<T: Real>(points: &[[T; 4]]) -> (BVec<T>, Bern<T>) {
    let channel = |c: usize| Bern(points.iter().map(|p| p[c]).collect());
    ([channel(0), channel(1), channel(2)], channel(3))
}

/// **The cover of a row of both faces' spline charts** over the edge's
/// span `(t0, t1)` (module docs): each face's chart posed so the row is
/// its `v`-start ([`Posed`]), the two rows one homogeneous net (the minus
/// chart's `u` reversed where its row runs the other way), and on each
/// knot span of the row within the edge `det(Bn, Dn₊, Dn₋)` over
/// `|Bn × Dn₊|·|Bn × Dn₋| / |Bn|`, where `Bn = A₀′W₀ − A₀W₀′` and
/// `Dn = A₁W₀ − A₀W₁` (`A_j`, `W_j` the homogeneous row `j` of the posed
/// net) are the row's and the derivative across it's numerators over
/// `W₀²`. The sine's sign is the posed charts' turned back to the faces'
/// own chart normals and to the carrier's direction (`rate`, the plus
/// image's way along the row).
///
/// `None` where an image is no iso line along a domain side of its chart,
/// or the two rows are not one net.
///
/// # Errors
///
/// Where the image's way along the row, or a knot span's place against
/// the edge's ends, lands in the band.
pub(crate) fn net_cover<T: Decide>(
    [(plus, image_plus), (minus, image_minus)]: [(&geom::NurbsSurface<T>, &crate::Pcurve<T>); 2],
    (t0, t1): (T, T),
    band: Band,
) -> Option<Result<Vec<Piece<T>>, Indeterminate>> {
    let affine = |image: &crate::Pcurve<T>| match *image {
        crate::Pcurve::IsoLine { at0, rate, .. } => Some((at0, rate)),
        _ => None,
    };
    let ((at0, rate), _) = (affine(image_plus)?, affine(image_minus)?);
    let posed_plus = Posed::of(plus, image_plus)?;
    let mut posed_minus = Posed::of(minus, image_minus)?;
    if !posed_plus.same_row(&posed_minus) {
        posed_minus = Posed {
            chart: posed_minus.chart.reversed_u(),
            flips: !posed_minus.flips,
        };
        if !posed_plus.same_row(&posed_minus) {
            return None;
        }
    }
    Some(net_pieces(
        [&posed_plus, &posed_minus],
        (at0, rate),
        (t0, t1),
        band,
    ))
}

fn net_pieces<T: Decide>(
    [plus, minus]: [&Posed<T>; 2],
    (at0, rate): (T, T),
    (t0, t1): (T, T),
    band: Band,
) -> Result<Vec<Piece<T>>, Indeterminate> {
    use geom_core::Sign;
    let way = crate::dihedral::decide_nonzero("contact_row_way", Margin::of(rate), band)?;
    let negated = plus.flips != minus.flips;
    let flip = matches!(way, NonzeroSign::Negative) != negated;
    let (ua, ub) = {
        let (a, b) = (at0 + rate * t0, at0 + rate * t1);
        match way {
            NonzeroSign::Positive => (a, b),
            NonzeroSign::Negative => (b, a),
        }
    };
    let t_of = |u: T| (u - at0) / rate;
    let knots = plus.chart.knot_values_u();
    let p = knots.degree();
    let values = knots.values();
    let nets = [plus.row(0), plus.row(1), minus.row(0), minus.row(1)];
    let breaks: Vec<(T, usize)> = knots.runs().collect();
    let mut last = 0_usize;
    let mut pieces = Vec::new();
    let place = |x: T| crate::dihedral::decide("contact_row_span", Margin::of(x), band);
    for (j, w) in breaks.windows(2).enumerate() {
        last += w[0].1;
        let ((b0, _), (b1, _)) = (w[0], w[1]);
        // Whether the span reaches into the edge at all, and where the
        // edge's ends fall inside it.
        if place(b1 - ua)? != Sign::Positive || place(ub - b0)? != Sign::Positive {
            continue;
        }
        let span = b1 - b0;
        let zero = T::zero();
        let xa = if place(ua - b0)? == Sign::Positive {
            (ua - b0) / span
        } else {
            zero
        };
        let xb = if place(b1 - ub)? == Sign::Positive {
            (ub - b0) / span
        } else {
            T::one()
        };
        let k = last - 1;
        let at = |net: &[[T; 4]]| homogeneous_span(&bezier_span(values, p, k, net));
        let restrict = |b: &Bern<T>| b.split_at(xb).0.split_at(xa / xb).1;
        let restrict_v = |v: &BVec<T>| v.clone().map(|c| restrict(&c));
        let [(a0, w0), (a1, w1), (m0, v0), (m1, v1)] = nets.clone().map(|net| {
            let (a, w) = at(&net);
            (restrict_v(&a), restrict(&w))
        });
        let bn = bvec_minus(
            &bvec_times(&a0.clone().map(|c| c.derivative()), &w0),
            &bvec_times(&a0, &w0.derivative()),
        );
        let across = |row0: &BVec<T>, wt0: &Bern<T>, row1: &BVec<T>, wt1: &Bern<T>| {
            bvec_minus(&bvec_times(row1, wt0), &bvec_times(row0, wt1))
        };
        let (dp, dm) = (across(&a0, &w0, &a1, &w1), across(&m0, &v0, &m1, &v1));
        let det = bvec_dot(&bn, &bvec_cross(&dp, &dm));
        let sine = if flip { det.scaled(-T::one()) } else { det };
        let (cp, cm) = (bvec_cross(&bn, &dp), bvec_cross(&bn, &dm));
        let (s, e) = (b0 + span * xa, b0 + span * xb);
        pieces.push(Piece::first(
            u32::try_from(j).unwrap_or(u32::MAX),
            ParamMap::Affine(t_of(s), t_of(e)),
            sine,
            vec![bvec_dot(&bn, &bn)],
            vec![bvec_dot(&cp, &cp), bvec_dot(&cm, &cm)],
        ));
    }
    Ok(pieces)
}

// ---------------------------------------------------------------------
// The reader
// ---------------------------------------------------------------------

/// **The contact of two faces along `carrier` over `span`, by whichever
/// identity means the geometry admits** (module docs): two analytic faces
/// along a line or a conic, or two spline faces each holding the edge as
/// a row of its chart (`image`, the face's image on the carrier's own
/// parameter). `None` where neither reaches the edge, whatever its class:
/// there a crease is carried by the turn bound and a tangency is not
/// read.
pub(crate) fn contact_over<T: Decide>(
    faces: [(&Surface<T>, Option<&crate::Pcurve<T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arms: ContactArms<T>,
    band: Band,
) -> Option<Result<Contact<T>, Indeterminate>> {
    let [(plus, image_plus), (minus, image_minus)] = faces;
    if conic_reaches([plus, minus], carrier) {
        let cover = conic_cover([plus, minus], carrier, span)?;
        return Some(decide_cover(cover, arms, band));
    }
    let charts = [plus.spline_chart()?, minus.spline_chart()?];
    let cover = net_cover(
        [(charts[0], image_plus?), (charts[1], image_minus?)],
        span,
        band,
    )?;
    Some(cover.and_then(|cover| decide_cover(cover, arms, band)))
}
