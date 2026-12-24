#![allow(warnings, clippy::all, clippy::pedantic, clippy::disallowed_methods)]

use std::borrow::Cow;

use geom_core::decision::Escalation;
use geom_core::{Band, Decide, Indeterminate, Lever, Margin, NonzeroSign, Real, Sign, Vec3};

use geom::{Curve3, Surface};

use crate::contact::{ContactArms, ContactRead, LazyArm};

/// A touch's rows at the reach: a touch and a crossing are two actions.
const CONTACT_TOUCH_ROWS: crate::ReachRows<ContactRead, crate::EverySign> = crate::ReachRows {
    name: ContactRead::Touch,
    straddle: ContactRead::TouchStraddle,
    acts: crate::EverySign,
};

/// How many times the cover halves a piece it cannot decide.
const DEPTH: u8 = 10;

/// How many pieces the cover reads in all before it stops halving.
const READS: usize = 512;

/// How many pieces a conic's span is cut into first: a whole turn's
/// eighths, so each piece's half-angle stays within `tan(π/16)`.
const CONIC_PIECES: u32 = 8;

/// **A point of the reader's cover of an edge**: the cover's first cut
/// `piece` (a conic span's eighth, a line's whole span, a spline
/// carrier's knot span, on a wall's row the stretch between two
/// breakpoints of the edge's curve or of a row, or on an arc rim the knot
/// span's index in the row chart's own order), at the fraction
/// `num / 2^depth` along it, in the edge's order but on an arc rim walked
/// against its chart.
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

/// **Where a crease's faces close toward its edge's ends** (C7), where
/// both ends were read: whether they close at each with the crease's own
/// sign, or are decided apart up to that end. Closed there, the two faces
/// are tangent at that vertex, flat or folded, to within ε. Neither the
/// order they close at nor the sine's derivative at the vertex is kept, and
/// neither may be read off it.
///
/// Both ends are read of every crease between two analytic faces along a
/// line, a conic or a spline carrier. They are not kept of a crease beside
/// a spline face, which no reader asks, and not read of one its faces'
/// turn bound carried
/// ([`crate::WedgeWalk`]), which no cover read: that crease holds no
/// `CreaseCloses` at all.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CreaseCloses {
    /// At the span's start.
    pub start: bool,
    /// At the span's end.
    pub end: bool,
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
        let held = core::iter::empty();
        // A cone along a spline carrier is held by the piece itself.
        let along_spline = matches!(self.carrier, Curve3::Nurbs(_));
        let read = self.over_stretch((a.min(b), a.max(b)), along_spline)?;
        Some(held.fold(read, least_arms))
    }

    /// The faces' arms over the whole edge ([`Self::over`]).
    fn over_edge(self) -> Option<Bounds<T>> {
        self.over_stretch(self.span, false)
    }

    /// The faces' arms over `piece`, a cone's left out where the caller
    /// holds it (`cones_held`) or it is a ruling's.
    fn over_stretch(self, piece: (T, T), cones_held: bool) -> Option<Bounds<T>> {
        let held = cones_held || matches!(self.carrier, Curve3::Line(_));
        self.faces
            .into_iter()
            .filter(|face| !(held && matches!(face, Surface::Cone { .. })))
            .try_fold((None, None), |bounds: Bounds<T>, face| {
                // Only a cone's arm varies along the carrier; any other
                // face's is one over every stretch, the edge's.
                let stretch = match face {
                    Surface::Cone { .. } => piece,
                    _ => self.span,
                };
                let arms = crate::curvature_arm::arms_along(face, self.carrier, stretch)?;
                Some(least_arms(bounds, arms))
            })
    }
}

/// An arm bounded from below and from above, each `None` where nothing
/// bounds it.
type Bounds<T> = (Option<Lever<T>>, Option<Lever<T>>);

/// `bounds` folded with one more face's arm, from below and from above.
fn least_arms<T: Real>((lo, hi): Bounds<T>, (l, h): (Lever<T>, Lever<T>)) -> Bounds<T> {
    (
        Some(lo.map_or(l, |lo| lo.min(l))),
        Some(hi.map_or(h, |hi| hi.min(h))),
    )
}

impl<T: Real> core::fmt::Debug for AlongFaces<'_, T> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str("AlongFaces")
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
    /// An arc rim's sub-arc map read back ([`RowRun::Arc`]): the chart
    /// parameter `g` runs `from + (to − from)·x` within sub-arc `k`.
    SubArc(SubArc<T>),
}

/// One sub-arc of an arc rim's map ([`crate::Pcurve::IsoArc`]), with a
/// stretch of its chart parameter `g`.
#[derive(Clone, Copy, Debug)]
pub(crate) struct SubArc<T> {
    from: T,
    to: T,
    /// The sub-arc's index and the sub-arc count.
    k: T,
    m: T,
    /// The carrier parameter at the sub-arc's middle.
    middle: T,
    /// `tan(h/4)`, `h` the sub-arc's sweep.
    tan_q: T,
    /// The sub-arc's skew, where the row's end weights differ.
    skew: Option<T>,
}

impl<T: Real> ParamMap<T> {
    fn at(self, x: T) -> T {
        match self {
            Self::Affine(t0, t1) => t0 + (t1 - t0) * x,
            Self::HalfAngle(c, tau) => {
                let s = tau * (x + x - T::one());
                c + (s.atan() + s.atan())
            }
            Self::SubArc(arc) => {
                let sigma = (arc.from + (arc.to - arc.from) * x) * arc.m - arc.k;
                let s = arc
                    .skew
                    .map_or(sigma, |l| sigma / (l * (T::one() - sigma) + sigma));
                arc.middle + crate::edge_nurbs::sub_arc_angle_at_fraction(s, arc.tan_q)
            }
        }
    }
}

/// **How a row image runs along its chart's row**: its moving
/// coordinate as a function of the carrier's parameter. An iso line's is
/// affine in it; an arc rim's is the arc's own sub-arc map
/// ([`crate::Pcurve::IsoArc`]), increasing with it on every sub-arc.
#[derive(Clone, Copy)]
enum RowRun<'a, T: Real> {
    Line {
        at0: T,
        rate: T,
    },
    Arc {
        g0: T,
        gd: T,
        t0: T,
        angle: T,
        breaks: &'a geom_core::spline::KnotVector,
        ends: &'a [T],
    },
}

impl<'a, T: geom_core::spline::SpanLocate> RowRun<'a, T> {
    /// The image's run, where it is an iso row.
    fn of(image: &'a crate::Pcurve<T>) -> Option<Self> {
        match image {
            crate::Pcurve::IsoLine { at0, rate, .. } => Some(Self::Line {
                at0: *at0,
                rate: *rate,
            }),
            crate::Pcurve::IsoArc {
                g0,
                gd,
                t0,
                angle,
                breaks,
                ends,
                ..
            } => Some(Self::Arc {
                g0: *g0,
                gd: *gd,
                t0: *t0,
                angle: *angle,
                breaks,
                ends,
            }),
            _ => None,
        }
    }

    /// The moving coordinate at the carrier's `t`.
    fn at(self, t: T) -> T {
        match self {
            Self::Line { at0, rate } => at0 + rate * t,
            Self::Arc {
                g0,
                gd,
                t0,
                angle,
                breaks,
                ends,
            } => g0 + gd * crate::pcurve_cache::iso_arc_g(t, t0, angle, breaks, ends),
        }
    }

    /// The carrier's map over the moving coordinate's stretch `(s, e)`.
    fn map(self, (s, e): (T, T)) -> ParamMap<T> {
        match self {
            Self::Line { at0, rate } => ParamMap::Affine((s - at0) / rate, (e - at0) / rate),
            Self::Arc {
                g0,
                gd,
                t0,
                angle,
                breaks,
                ends,
            } => {
                let (from, to) = ((s - g0) / gd, (e - g0) / gd);
                let spans = crate::pcurve_cache::iso_arc_spans(breaks);
                let half = T::from_f64(0.5);
                // The stretch lies in one sub-arc: a knot span of the row
                // is never wider than one.
                // Poison where none is located, as the map itself answers.
                let k = ((from + to) * half)
                    .locate_spans(breaks)
                    .map(|set| set.first.index().saturating_sub(breaks.degree()));
                let (kt, m) = (
                    k.map_or_else(geom_core::poison, T::integer),
                    T::integer(spans),
                );
                let h = angle / m;
                ParamMap::SubArc(SubArc {
                    from,
                    to,
                    k: kt,
                    m,
                    middle: t0 + (kt + half) * h,
                    tan_q: crate::edge_nurbs::sub_arc_tan_quarter(h),
                    skew: k
                        .and_then(|k| Some((*ends.get(k)?, *ends.get(k + 1)?)))
                        .map(|(a, b)| crate::pcurve_cache::iso_arc_skew(a, b)),
                })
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
    /// Whether the directions the sine is between are there on the first
    /// cut: a premise of every reading ([`norm_bounds`]).
    regular: Regular,
    /// Each cone's arm along the ruling the piece lies on.
    rulings: Vec<Ruling<T>>,
    /// Each cone's parallel radius along a spline carrier.
    parallels: Vec<Parallel<T>>,
    /// Whether it is one of several pairings of the pieces beside an open
    /// cut ([`stretches`]), not all of which the edge holds: it stands only
    /// where it reads as the pieces on either side do.
    open: bool,
}

/// **Whether the directions a piece's sine is between are defined along
/// it**: the carrier's tangent and each face's normal, so no norm the
/// sine is over vanishes identically and each vanishes at isolated points
/// at most. Where one does vanish identically its numerator is nothing but
/// rounding, finite and of some sign, and any class read off it is
/// noise's: so a piece is read only where this holds ([`norm_bounds`]).
#[derive(Clone, Copy, Debug)]
enum Regular {
    /// Not asked: it holds of every such piece. A line's or a conic's
    /// derivative vanishes nowhere, and an analytic face's field along
    /// one ([`Field`]) at a chart's singular points alone.
    ByConstruction,
    /// Asked, and decided ([`Regular::decide`]).
    Decided,
    /// Asked, and not decided: the piece reads no class.
    Undecided(Indeterminate),
}

impl Regular {
    /// Decided past the band ([`ContactRead::RowRegular`]) in metres: how far
    /// the row runs over the span, and how far each chart leaves it square
    /// to it, `|Bn × Dn| / |Bn|`, from the squares `run` and `normals` of
    /// `Bn` and each `Bn × Dn`, over the row's `weight`². The greatest
    /// coefficient of a square stands for it: a square is identically zero
    /// only where all of them are, and a chart collapsed at one end alone
    /// keeps the others. A chart whose second net row is its first, or
    /// slides along it, leaves the row nowhere and has no normal there.
    fn decide<T: Decide>(run: &Bern<T>, normals: &[Bern<T>], weight: &Bern<T>, band: Band) -> Self {
        let normals: Vec<_> = normals.iter().map(|n| (n, weight)).collect();
        Self::about((run, T::one()), &normals, weight, band)
    }

    /// [`Self::decide`] of a run and of walls each over its own weight:
    /// the edge's own curve is no wall's row, and its weight is not theirs.
    /// The run is how far the edge would go at the span's greatest rate
    /// over `over` of the span's lengths in the parameter, the whole
    /// edge's: a stretch has a direction however short it is, and one the
    /// curve stands still on has none. "None" is the band's answer and no
    /// accident: a rate that goes no more than the band over the whole edge
    /// is decided to be none, and one in band, as where a curve slows toward
    /// a cusp, escalates as that. Either way the piece reads no class.
    fn about<T: Decide>(
        (run, over): (&Bern<T>, T),
        normals: &[(&Bern<T>, &Bern<T>)],
        weight: &Bern<T>,
        band: Band,
    ) -> Self {
        use geom_core::k_stats::{Ended, Unanswered, read_in_turn};
        let top = |b: &Bern<T>| b.hull().1;
        let along = top(run);
        let far = over * along.sqrt() / top(weight).powi(2);
        // Where the curve stands still each quotient is 0/0, and the run
        // alone answers.
        let least = normals
            .iter()
            .map(|(n, w)| (top(n) / along).sqrt() / top(w).powi(2))
            .fold(far, T::min);
        let least = along.select_le_zero(far, least);
        let read = read_in_turn(ContactRead::RowRegular, [least], |length| {
            Ok::<_, core::convert::Infallible>(
                crate::dihedral::decide_positive(ContactRead::RowRegular, Margin::of(length), band)
                    .map(|_| Sign::Positive)
                    .map_err(|cause| Ended {
                        ending: cause.erased().into(),
                        report: (),
                    }),
            )
        });
        let Ok(read) = read;
        match read {
            Ok(_) => Self::Decided,
            // reader_door: refusal — the piece reads no class, and hands this escalation on as its own
            Err(Unanswered::Escalated { escalation, .. }) => Self::Undecided(escalation),
            // reader_door: refusal — as above, with no margin to hand on
            Err(Unanswered::Unrecorded { .. }) => {
                Self::Undecided(crate::dihedral_side::unread(ContactRead::RowRegular, band))
            }
        }
    }
}

/// **A cone's parallel radius along a spline carrier, over a piece**:
/// the carrier's distance from the axis, as its square's numerator and
/// denominator, both Bernstein forms over the piece, so a piece halved
/// reads the arm of its own half.
#[derive(Clone, Debug)]
pub(crate) struct Parallel<T> {
    num: Bern<T>,
    den: Bern<T>,
}

impl<T: Real> Parallel<T> {
    /// Along `h`, about the axis through `apex` along the unit `axis`.
    fn along((apex, axis): (geom_core::Point3<T>, Vec3<T>), h: &Homogeneous<T>) -> Option<Self> {
        let apex = Vec3::new(apex.x, apex.y, apex.z);
        let rel = bvec_minus(&h.x, &bvec_along(apex, &h.q));
        let off = bvec_minus(&rel, &bvec_along(axis, &bvec_dot_const(&rel, axis)));
        Some(Self {
            num: bvec_dot(&off, &off)?,
            den: h.q.times(&h.q)?,
        })
    }

    /// The radius from below and from above.
    pub(crate) fn bounds(&self) -> (T, T) {
        let ((num_lo, num_hi), (den_lo, den_hi)) = (self.num.hull(), self.den.hull());
        (
            (num_lo.max(T::zero()) / den_hi).sqrt(),
            (num_hi / den_lo).sqrt(),
        )
    }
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
    fn first(
        origin: u32,
        map: ParamMap<T>,
        sine: Bern<T>,
        (up, down): (Vec<Bern<T>>, Vec<Bern<T>>),
        regular: Regular,
    ) -> Self {
        Self {
            origin,
            num: 0,
            depth: 0,
            map,
            sine,
            up,
            down,
            regular,
            rulings: Vec::new(),
            parallels: Vec::new(),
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
        let (p0, p1): (Vec<_>, Vec<_>) = self
            .parallels
            .iter()
            .map(|r| {
                let ((a, b), (c, d)) = (r.num.halves(), r.den.halves());
                (Parallel { num: a, den: c }, Parallel { num: b, den: d })
            })
            .unzip();
        let half = |num, sine, (up, down), rulings, parallels| Self {
            origin: self.origin,
            num,
            depth: self.depth + 1,
            map: self.map,
            sine,
            up,
            down,
            regular: self.regular,
            rulings,
            parallels,
            open: self.open,
        };
        [
            half(2 * self.num, s0, (u0, d0), r0, p0),
            half(2 * self.num + 1, s1, (u1, d1), r1, p1),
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
    /// Whether the faces close there: not where only a cone's arm closes,
    /// at its apex, and the faces stay apart.
    closes: bool,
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
    /// One of several pairings of the pieces beside an open cut, which
    /// does not read as they do ([`settle_open`]).
    AtOdds,
}

impl PieceRead {
    /// Whether it is a class.
    fn decided(self) -> bool {
        !matches!(self, Self::Undecided(_) | Self::AtOdds)
    }

    /// The crossing's sign, read whole or one order down.
    fn crossing(self) -> Option<NonzeroSign> {
        match self {
            Self::Crossing(sign) | Self::Closing(_, EndRead { sign, .. }) => Some(sign),
            Self::Touching | Self::Undecided(_) | Self::AtOdds => None,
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

/// A piece's `√(Π up / Π down)` bounded from below (`least`) and from
/// above (`most`), of a piece none of whose norms vanishes identically
/// ([`norm_bounds`]).
#[derive(Clone, Copy, Debug)]
struct Norms<T> {
    least: T,
    most: T,
}

impl<T: Decide> Norms<T> {
    /// The magnitude, bounded from above, of a form of coefficients at
    /// most `bound` over these norms. A form whose coefficients are all
    /// exactly zero vanishes identically, and no norm
    /// does, so its magnitude is zero at every point but the isolated ones
    /// where a norm vanishes, whatever `most` reads: it is unbounded
    /// beside a collapsed side's vertex, where the chart's normal
    /// vanishes. The expression holds the choice
    /// ([`Real::select_le_zero`]): a coefficient that is zero at this
    /// run's parameters need not be zero at others.
    fn magnitude(self, bound: T) -> T {
        bound.select_le_zero(T::zero(), bound * self.most)
    }
}

/// **The norms of `p`** ([`Norms`]), which every reading of its sine is
/// over: the one door to them, so a piece whose directions are not decided
/// there ([`Regular`]) reads no touch, no crossing and no end.
///
/// # Errors
///
/// The escalation [`Regular::decide`] left.
fn norm_bounds<T: Decide>(p: &Piece<T>) -> Result<Norms<T>, Indeterminate> {
    if let Regular::Undecided(cause) = p.regular {
        return Err(cause);
    }
    let zero = T::zero();
    let product = |f: &[Bern<T>]| {
        f.iter().fold((T::one(), T::one()), |(lo, hi), b| {
            let (l, h) = b.hull();
            (lo * l.max(zero), hi * h)
        })
    };
    let (ulo, uhi) = product(&p.up);
    let (dlo, dhi) = product(&p.down);
    Ok(Norms {
        least: (ulo / dhi).sqrt(),
        most: (uhi / dlo).sqrt(),
    })
}

/// A form's bounds over a piece whose norms are `norms`: from below where
/// it is positive, from below where it is negative (negated), and in
/// magnitude from above ([`Norms::magnitude`]).
fn form_bounds<T: Decide>(form: &Bern<T>, norms: Norms<T>) -> (T, T, T) {
    let (lo, hi) = form.hull();
    (
        lo * norms.least,
        -(hi * norms.least),
        norms.magnitude(lo.abs().max(hi.abs())),
    )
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
    core::iter::once(sine_factor(p, arms, faces))
        .chain(rulings)
        .collect()
}

/// The piece's sine, at the edge's arms: the factor every piece has.
fn sine_factor<'r, T: Decide>(
    p: &Piece<T>,
    arms: ContactArms<'r, T>,
    faces: Option<AlongFaces<'_, T>>,
) -> Factor<'r, T> {
    let (crossing, touching) = match faces.map(|faces| faces.over(p)) {
        None => (CrossingArm::Folded(arms.crossing, None), arms.touching),
        Some(None) => (CrossingArm::Unread, arms.touching),
        Some(Some((lo, hi))) => (
            CrossingArm::Folded(arms.crossing, lo),
            hi.map_or(arms.touching, |hi| arms.touching.folded(hi)),
        ),
    };
    Factor {
        form: p.sine.clone(),
        crossing,
        touching,
        closes: Closes::EitherEnd,
    }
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
        crate::Levered::first_hull_bound(magnitude),
        touching,
        band,
    )
    .map_err(Escalation::erased)?;
    Ok(match decided.sign {
        Sign::Zero => geom_core::k_stats::Magnitude::Zero,
        Sign::Positive | Sign::Negative => geom_core::k_stats::Magnitude::Positive,
    })
}

/// A factor's touch ([`touch`]).
fn factor_touch<T: Decide>(
    f: &Factor<'_, T>,
    norms: Norms<T>,
    band: Band,
) -> Result<geom_core::k_stats::Magnitude, Indeterminate> {
    touch(form_bounds(&f.form, norms).2, f.touching, band)
}

/// A factor's bound off zero with `sign`, levered at its crossing arm: a
/// bound over the piece, which every door that decides it marks as one
/// ([`Margin::hull_bound`]).
///
/// # Errors
///
/// The arm unread, as the escalation it is.
fn factor_margin<T: Decide>(
    f: &Factor<'_, T>,
    sign: NonzeroSign,
    norms: Norms<T>,
    band: Band,
) -> Result<Margin<T>, Indeterminate> {
    let (positive, negative, _) = form_bounds(&f.form, norms);
    let x = match sign {
        NonzeroSign::Positive => positive,
        NonzeroSign::Negative => negative,
    };
    let arm = f
        .crossing
        .get()
        .ok_or_else(|| crate::dihedral_side::unread(ContactRead::Crossing, band))?;
    Ok(Margin::levered(x, arm))
}

/// Whether a factor is decided off zero with `sign` at its crossing arm:
/// `false` where that is decided against, which is an answer and leaves no
/// escalation.
///
/// # Errors
///
/// The decision's escalation, or the arm unread.
fn factor_crosses<T: Decide>(
    f: &Factor<'_, T>,
    sign: NonzeroSign,
    norms: Norms<T>,
    band: Band,
) -> Result<bool, Indeterminate> {
    crosses(factor_margin(f, sign, norms, band)?, band)
}

/// Whether a crossing's margin ([`factor_margin`]) is decided off zero.
fn crosses<T: Decide>(margin: Margin<T>, band: Band) -> Result<bool, Indeterminate> {
    geom_core::k_stats::decide_passing(
        ContactRead::Crossing,
        margin.hull_bound(),
        band,
        geom_core::SizedPass::Positive,
    )
    .map(|read| read.sign == Sign::Positive)
    .map_err(Escalation::erased)
}

/// **The crossing's sign over `factors`**: positive, then negative, each
/// where every factor is decided off zero with it ([`factor_crosses`]).
/// The reader door's question, which records its answer once, under the
/// name of the one decision each attempt takes. A crossing piece's
/// verdict takes those decisions again at the sign this answered
/// ([`record`]), outside the door: the same question, answered.
///
/// # Errors
///
/// The question's one escalation, which the door has recorded. It quotes
/// the first sign left open, whichever that is: a sign decided against
/// ends its attempt with nothing to quote. Only where both are decided
/// against (the sine turns within the piece) does it quote a rejection, the
/// positive one.
fn crossing_sign<T: Decide>(
    factors: &[Factor<'_, T>],
    norms: Norms<T>,
    band: Band,
) -> Result<NonzeroSign, Indeterminate> {
    use geom_core::k_stats::{AttemptEnd, Ended, Unanswered};
    enum Attempt {
        Sign(NonzeroSign),
        /// Both signs decided against.
        Rejected,
    }
    let ended = |ending| Err(Ended { ending, report: () });
    let read = geom_core::k_stats::read_in_turn_after(
        ContactRead::Crossing,
        [
            Attempt::Sign(NonzeroSign::Positive),
            Attempt::Sign(NonzeroSign::Negative),
            Attempt::Rejected,
        ],
        |attempt, earlier| {
            Ok::<_, core::convert::Infallible>(match attempt {
                Attempt::Sign(sign) => {
                    let mut each = factors.iter().map(|f| factor_crosses(f, sign, norms, band));
                    match each.find(|read| !matches!(read, Ok(true))) {
                        None => Ok(match sign {
                            NonzeroSign::Positive => Sign::Positive,
                            NonzeroSign::Negative => Sign::Negative,
                        }),
                        Some(Ok(_)) => ended(AttemptEnd::Unread),
                        Some(Err(open)) => ended(open.into()),
                    }
                }
                Attempt::Rejected
                    if earlier.any(|ending, ()| matches!(ending, AttemptEnd::Undecided(_))) =>
                {
                    ended(AttemptEnd::Unread)
                }
                Attempt::Rejected => {
                    let against = factors.iter().try_for_each(|f| {
                        let margin = factor_margin(f, NonzeroSign::Positive, norms, band)?;
                        crate::dihedral::decide_positive(
                            ContactRead::Crossing,
                            margin.hull_bound(),
                            band,
                        )
                        .map_err(Escalation::erased)
                    });
                    let Err(rejection) = against else {
                        unreachable!("the positive attempt ended on a factor decided against it")
                    };
                    ended(rejection.into())
                }
            })
        },
    );
    match read {
        Ok(Ok(Sign::Positive)) => Ok(NonzeroSign::Positive),
        Ok(Ok(Sign::Negative)) => Ok(NonzeroSign::Negative),
        Ok(Ok(Sign::Zero)) => unreachable!("an attempt answers the nonzero sign it asked"),
        Ok(Err(Unanswered::Escalated { escalation, .. })) => Err(escalation),
        Ok(Err(Unanswered::Unrecorded { .. })) => {
            unreachable!("where neither sign is left open, the last attempt ends on a rejection")
        }
        Err(never) => match never {},
    }
}

/// **One piece's class**: a touch where any factor of its margin is
/// decided within the band at its touch's reach, a crossing where every
/// factor is decided off zero, of one sign, at its crossing arm, else
/// undecided with the first touch's escalation, or the crossing's where
/// every touch was decided.
fn classify<T: Decide>(
    p: &Piece<T>,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> PieceRead {
    let norms = match norm_bounds(p) {
        Ok(norms) => norms,
        Err(cause) => return PieceRead::Undecided(cause),
    };
    let factors = factors(p, arms, faces);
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
    match crossing_sign(&factors, norms, band) {
        Ok(sign) => PieceRead::Crossing(sign),
        Err(crossing) => PieceRead::Undecided(cause.unwrap_or(crossing)),
    }
}

/// **A factor of a piece that touches an end of the edge, read one order
/// down there** (C7): the form's lower orders at the end conceded at the
/// band, as a distance within ε of the vertex (their part of the form
/// bounded over the piece and decided a touch at `conceding`),
/// and the quotient by the next order decided off zero, with the crease's
/// sign. Order one, then two, each positive and then negative: one question
/// (`ContactRead::EndOrder`), asked through the reader door, so the record
/// holds the answer once and nothing of the attempts before it.
///
/// **The answer is the sign, and not the order it was read at**, which is
/// no fact of the edge: halving the piece halves its slope, so how far the
/// cover halved it moves the order.
///
/// **An order one left undecided is dropped with its attempt, and hides
/// nothing.** Every order's quotient ends in the form's last coefficient,
/// its value at the piece's far end, unscaled. Where order two answers a
/// sign, that value is decided off zero with it, so order one is decided
/// against the other sign, over the piece and at every member of its box.
/// A member may answer at order one, and then answers the same. Nor does
/// an order one whose own lower order was left undecided: order two
/// concedes no less, so it does not answer there.
///
/// In Bernstein form the quotient is exact:
/// `Bᵢⁿ(x) = C(n,i)/C(n−k,i−k)·xᵏ·Bᵢ₋ₖⁿ⁻ᵏ(x)` for `i ≥ k`. `None` where the
/// lower orders are not conceded or the quotient is not decided by order
/// two.
fn end_read_factor<T: Decide>(
    f: &Factor<'_, T>,
    conceding: crate::ReachBounds<'_, T>,
    norms: Norms<T>,
    end: End,
    band: Band,
) -> Option<NonzeroSign> {
    use geom_core::k_stats::{AttemptEnd, Ended, Magnitude, read_in_turn};
    let arm = f.crossing.get()?;
    let coefficients: Vec<T> = match end {
        End::Start => f.form.0.clone(),
        End::Finish => f.form.0.iter().rev().copied().collect(),
    };
    let n = coefficients.len() - 1;
    // Whether the faces leave the end with `sign`: the orders below `order`
    // conceded, and that one decided off zero.
    let leaves = |order: usize, sign: NonzeroSign| -> Result<bool, Indeterminate> {
        if order > n {
            return Ok(false);
        }
        let lower = coefficients[..order]
            .iter()
            .fold(T::zero(), |m, b| m.max(b.abs()));
        if touch(norms.magnitude(lower), conceding, band)? != Magnitude::Zero {
            return Ok(false);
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
        let x = match sign {
            NonzeroSign::Positive => lo,
            NonzeroSign::Negative => -hi,
        };
        geom_core::k_stats::decide_passing(
            ContactRead::EndOrder,
            Margin::levered(x * norms.least, arm).hull_bound(),
            band,
            geom_core::SizedPass::Positive,
        )
        .map(|read| read.sign == Sign::Positive)
        .map_err(Escalation::erased)
    };
    let tried = [1, 2]
        .into_iter()
        .flat_map(|order| [NonzeroSign::Positive, NonzeroSign::Negative].map(|sign| (order, sign)));
    let read = read_in_turn(ContactRead::EndOrder, tried, |(order, sign)| {
        let ended = |ending| Err(Ended { ending, report: () });
        Ok::<_, core::convert::Infallible>(match leaves(order, sign) {
            Ok(true) => Ok(sign.into()),
            Ok(false) => ended(AttemptEnd::Unread),
            Err(open) => ended(open.into()),
        })
    });
    match read {
        Ok(Ok(Sign::Positive)) => Some(NonzeroSign::Positive),
        Ok(Ok(Sign::Negative)) => Some(NonzeroSign::Negative),
        Ok(Ok(Sign::Zero)) => unreachable!("an attempt answers the nonzero sign it asked"),
        // No order answered: the piece stays undecided.
        Ok(Err(_)) => None,
        Err(never) => match never {},
    }
}

/// **A piece that touches an end of the edge, read one order down
/// there** (C7): each factor of its margin read one order down at the end
/// ([`end_read_factor`]), or decided off zero over the piece where it
/// does not close there, every one with one sign. A cone's arm along a
/// ruling closes exactly at its apex, so its factor is read one order
/// down there, and only there. `None` where a factor is neither, or two
/// read opposite signs.
///
/// It is decided as a distance between the faces, over the piece: what the
/// lower orders of the dihedral's sine carry there is within ε, and with
/// them set aside the sine has the crease's sign over all of it. A slope at
/// the vertex that leans the other way by less than ε over the piece is
/// conceded.
fn end_read<T: Decide>(
    p: &Piece<T>,
    end: End,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> Option<EndRead> {
    let norms = norm_bounds(p).ok()?;
    // The sine's lower orders are conceded at the edge's arms, not the
    // piece's: an arm alone closes no end but a ruling's at its apex, so
    // a face's arm shrinking toward an end concedes nothing the edge's
    // arms do not.
    let edge_touching = match faces.map(AlongFaces::over_edge) {
        Some(Some((_, Some(hi)))) => arms.touching.folded(hi),
        _ => arms.touching,
    };
    let (mut sign, mut closes) = (None, false);
    for f in &factors(p, arms, faces) {
        let conceding = match f.closes {
            Closes::EitherEnd => edge_touching,
            Closes::Apex(_) => f.touching,
        };
        let one_down = f
            .closes_at(end)
            .then(|| end_read_factor(f, conceding, norms, end, band));
        let read = match one_down.flatten() {
            Some(read) => {
                closes |= matches!(f.closes, Closes::EitherEnd);
                read
            }
            None => crossing_sign(core::slice::from_ref(f), norms, band).ok()?,
        };
        if sign.is_some_and(|s| s != read) {
            return None;
        }
        sign = Some(read);
    }
    sign.map(|sign| EndRead { sign, closes })
}

/// **The crossing of every one of `pieces` as one decision**: each
/// factor's least margin over them, each piece's with its own sign,
/// decided off zero. A least margin off zero is every piece's, and the
/// least is of the expressions ([`Real::min`]) and never of one piece
/// picked by its value: pieces a symmetric edge ties are told apart by
/// rounding alone, so a pick names another piece at other parameters.
/// `false` where it is not decided so.
fn all_cross<T: Decide>(
    pieces: &[(Piece<T>, PieceRead)],
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> bool {
    let margins = |(p, got): &(Piece<T>, PieceRead)| -> Option<Vec<T>> {
        let sign = got.crossing()?;
        let norms = norm_bounds(p).ok()?;
        factors(p, arms, faces)
            .iter()
            .map(|f| factor_margin(f, sign, norms, band).ok().map(Margin::value))
            .collect()
    };
    // The pieces of one cover have the same factors.
    let least = pieces.iter().map(margins).reduce(|a, b| {
        let (a, b) = (a?, b?);
        Some(a.into_iter().zip(b).map(|(x, y)| x.min(y)).collect())
    });
    least.flatten().is_some_and(|least| {
        least
            .into_iter()
            .all(|m| matches!(crosses(Margin::of(m), band), Ok(true)))
    })
}

/// **The touch of every one of `pieces` as one decision**: their sines'
/// greatest magnitude, an expression as [`all_cross`]'s least is, at the
/// greatest of their reaches, decided within the band, which bounds every
/// piece's. `false` where that is not decided so, though each piece's own
/// touch is: a cone's arm can differ from piece to piece, and a ruling's
/// factor can be the one that decides.
fn all_touch<T: Decide>(
    pieces: &[(Piece<T>, PieceRead)],
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> bool {
    let sine = |(p, _): &(Piece<T>, PieceRead)| {
        let norms = norm_bounds(p).ok()?;
        let sine = sine_factor(p, arms, faces);
        Some((form_bounds(&sine.form, norms).2, sine.touching))
    };
    let greatest = pieces.iter().map(sine).reduce(|a, b| {
        let ((x, a), (y, b)) = (a?, b?);
        Some((x.max(y), a.greatest(b)))
    });
    greatest.flatten().is_some_and(|(magnitude, reach)| {
        matches!(
            touch(magnitude, reach, band),
            Ok(geom_core::k_stats::Magnitude::Zero)
        )
    })
}

/// Records, in the caller's frame, the decisions that read `p` as `got`:
/// its crossing's, its touch's, or its reading one order down. A touch
/// records only `touched`, the factor it was decided by (found aside by
/// the caller), never the factors before it left undecided. A piece left
/// undecided records its whole reading: each touch left undecided, then the
/// crossing's one escalation, which is the only one where every touch was
/// decided. Hands back the reading recorded, so an undecided piece's cause
/// is one the log holds: the first of that reading's, or the one its cut
/// left where no direction is decided ([`Regular`]).
fn record<T: Decide>(
    p: &Piece<T>,
    got: PieceRead,
    touched: Option<usize>,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> PieceRead {
    // Each decision is the piece's reading again, already taken detached:
    // recorded here, its outcome is that reading's. A piece with no norms
    // to read over took none: its cause is on the frame already, from where
    // its cut was made ([`Regular::decide`]), and is not asked again.
    let norms = match norm_bounds(p) {
        Ok(norms) => norms,
        Err(cause) => return PieceRead::Undecided(cause),
    };
    match got {
        PieceRead::Closing(end, _) => {
            let _recorded = end_read(p, end, arms, faces, band);
        }
        PieceRead::Crossing(sign) => {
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
        PieceRead::Undecided(_) => return classify(p, arms, faces, band),
        PieceRead::AtOdds => {}
    }
    got
}

/// **A pairing that reads otherwise than the pieces beside its cut decides
/// nothing** ([`Piece::open`]): the edge may not hold it, so it refutes no
/// class, and it may, so none is established over it. Nor does a pairing
/// with no piece beside it, on an edge that is one open cut. One that reads
/// no class is at odds with them too. **The cause named is always the open
/// order** ([`ContactRead::RowOrder`]), and never the pairing's own: which
/// pairing comes first is the order the walls were handed in, which the
/// edge does not know. It is recorded once, where it is handed back, alike
/// at every scalar whose cuts are the same.
fn settle_open<T: Decide>(read: &mut [(Piece<T>, PieceRead)]) {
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
            read[k].1 = PieceRead::AtOdds;
        }
    }
}

/// **The contact over a cover** (module docs): every first cut read,
/// each piece that decides nothing halved up to [`DEPTH`] times within
/// [`READS`] reads in all, a piece that touches an end of the edge read
/// one order down there first ([`end_read`]), each piece at the arms
/// over its own stretch (`faces`, where the cover lies between analytic
/// faces). Pieces are explored with their decisions detached; the
/// verdict's own decisions are then recorded: each closing end's reading,
/// or where no end closes every crossing's as one ([`all_cross`]); every
/// touch's as one ([`all_touch`]); the two pieces that disagree; or the
/// whole reading of the first piece left undecided. So a crossing's record
/// does not turn on how far its cover halved, which a box and its member
/// may differ in.
///
/// No comparison of two margins' values picks a piece, but two choices of
/// what to record rest on what is decided at this run's parameters: whether
/// the one decision of all the pieces is reached, or the first piece's is
/// recorded in its place; and which of a touch's factors decides it first.
/// So the record is one expression at every parameter where those two come
/// out alike, and two builds they come out differently for record different
/// margins.
///
/// # Errors
///
/// The escalation of the first piece left undecided, where no two
/// decided pieces disagree, as [`record`] hands it back.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: each piece is explored aside and its recording dropped; the verdict's own decisions are taken again in the caller's frame (`record`), a touch's deciding factor found aside first, all of a verdict's pieces as one only where that is decided, and an undecided piece's whole reading, whose escalation is returned"
)]
pub(crate) fn decide_cover<T: Decide>(
    first: Vec<Piece<T>>,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> Result<Contact<T>, Indeterminate> {
    let origins = first.iter().map(|p| p.origin);
    let (Some(first_origin), Some(last_origin)) = (origins.clone().min(), origins.max()) else {
        return Err(crate::dihedral_side::unread(ContactRead::Touch, band));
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
            // Halving finds no direction where the cut has none.
            PieceRead::Undecided(_)
                if norm_bounds(&piece).is_ok()
                    && piece.depth < DEPTH
                    && spent + queue.len() < READS =>
            {
                queue.extend(piece.halves());
            }
            got => read.push((piece, got)),
        }
    }
    read.sort_by_key(|(p, _)| p.key());
    settle_open(&mut read);
    // A piece's decisions recorded in the caller's frame (`record`), a
    // touch's by the factor found aside to decide it.
    let take = |p: &Piece<T>, got: PieceRead| {
        let touched = matches!(got, PieceRead::Touching).then(|| -> Option<usize> {
            let norms = norm_bounds(p).ok()?;
            factors(p, arms, faces).iter().position(|f| {
                matches!(
                    geom_core::k_stats::detached(|| factor_touch(f, norms, band)).0,
                    Ok(geom_core::k_stats::Magnitude::Zero)
                )
            })
        });
        record(p, got, touched.flatten(), arms, faces, band);
    };
    // Pieces read one way, recorded by `one` decision of them all where that
    // is decided, and else by the first's: each piece's is decided, but not
    // always by means that decide the one. The first's margin is then a
    // decided one and not the verdict's tightest, which may be another
    // piece's.
    let take_all = |one: &dyn Fn() -> bool| {
        let (decided, recording) = geom_core::k_stats::detached(one);
        if decided {
            geom_core::k_stats::splice(recording);
        } else if let Some((p, got)) = read.first() {
            take(p, *got);
        }
    };
    let decided: Vec<usize> = (0..read.len()).filter(|&k| read[k].1.decided()).collect();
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
    if let Some(&(ref piece, got)) = read.iter().find(|(_, r)| !r.decided()) {
        if matches!(got, PieceRead::AtOdds) {
            return Err(crate::dihedral_side::unread(ContactRead::RowOrder, band));
        }
        return match record(piece, got, None, arms, faces, band) {
            PieceRead::Undecided(cause) => Err(cause),
            decided => unreachable!("one piece read twice, undecided and then {decided:?}"),
        };
    }
    let Some((_, verdict)) = read.first() else {
        return Err(crate::dihedral_side::unread(ContactRead::Touch, band));
    };
    if let Some(sign) = verdict.crossing() {
        // Where an end closes, the ends' readings are the whole record. A
        // crossing beside them may be only the half that a box had to cut,
        // of a piece that its member settled at the end.
        let closing = |got: &PieceRead| matches!(got, PieceRead::Closing(..));
        if read.iter().any(|(_, got)| closing(got)) {
            for (p, got) in read.iter().filter(|(_, got)| closing(got)) {
                take(p, *got);
            }
        } else {
            // Every piece is a crossing here.
            take_all(&|| all_cross(&read, arms, faces, band));
        }
        let first_jump = (1..read.len()).find(|&k| !read[k - 1].1.same(read[k].1));
        return Ok(match first_jump {
            Some(k) => Contact::Crossings {
                at: read[k].0.start(),
            },
            None => {
                let at = |end: End| {
                    read.iter().any(|(_, got)| {
                        matches!(*got, PieceRead::Closing(e, EndRead { closes: true, .. }) if e == end)
                    })
                };
                // Kept of a cover between analytic faces alone: an arc rim's
                // is read off its walls' rows, which may run against the
                // edge, and no reader asks the closes of any other.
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
            take_all(&|| all_touch(&read, arms, faces, band));
            Ok(Contact::Touching)
        }
        PieceRead::Undecided(cause) => Err(cause),
        PieceRead::AtOdds => unreachable!("a pairing at odds is returned above"),
        PieceRead::Crossing(_) | PieceRead::Closing(..) => {
            unreachable!("a crossing is read above")
        }
    }
}

// ---------------------------------------------------------------------
// Two analytic faces along a line, a conic or a spline carrier
// ---------------------------------------------------------------------

/// **The carrier over one piece, homogeneous**: its point `x / q` and its
/// derivative `d / q` in the piece's own parameter, each over the
/// piece's `[0, 1]`.
struct Homogeneous<T> {
    x: BVec<T>,
    q: Bern<T>,
    d: BVec<T>,
}

impl<T: Real> Homogeneous<T> {
    /// A spline's row over a whole knot span. `None` past the degree a
    /// product is exact at.
    fn of(row: (BVec<T>, Bern<T>)) -> Option<Self> {
        Self::over(row, SpanPart::WHOLE)
    }

    /// A spline's row, given over a whole knot span, over `part` of it, `d`
    /// along the carrier's own direction by a positive multiple
    /// ([`SpanPart`]).
    fn over(row: (BVec<T>, Bern<T>), part: SpanPart<T>) -> Option<Self> {
        let cut = RowCut::of(row, part);
        let d = cut.derivative()?;
        let RowCut { a: x, w: q, .. } = cut;
        Some(Self { x, q, d })
    }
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

// ---------------------------------------------------------------------
// A row's knot spans
// ---------------------------------------------------------------------

/// Each nonempty knot span's knot index, the one it starts at, in order.
fn span_indices<T: Real>(knots: &geom_core::spline::Knots<T>) -> Vec<usize> {
    let runs: Vec<(T, usize)> = knots.runs().collect();
    runs[..runs.len() - 1]
        .iter()
        .scan(0, |last, &(_, multiplicity)| {
            *last += multiplicity;
            Some(*last - 1)
        })
        .collect()
}

/// The knot span starting at knot index `k` of the homogeneous `net`, its
/// point and weight in Bernstein form, by the blossom
/// ([`geom_core::spline::pieces::span_row`]).
fn span_row<T: Decide>(
    knots: &geom_core::spline::Knots<T>,
    net: &[[T; 4]],
    k: usize,
) -> Option<(BVec<T>, Bern<T>)> {
    let (p, values) = (knots.degree(), knots.values());
    let channel = |c: usize| {
        let active: Vec<T> = net[k - p..=k].iter().map(|q| q[c]).collect();
        geom_core::spline::pieces::span_row(&active, values, k - p, (values[k], values[k + 1]))
            .map(Bern)
    };
    Some(([channel(0)?, channel(1)?, channel(2)?], channel(3)?))
}

/// **The part of a knot span an edge covers**, from and to, as fractions of
/// the span; `None` where that end is the span's own knot. There nothing is
/// cut: a cut at the end itself is the form again, but in an enclosure each
/// of its steps rounds outward.
#[derive(Clone, Copy, Debug)]
struct SpanPart<T>((Option<T>, Option<T>));

impl<T: Real> SpanPart<T> {
    /// The whole span.
    const WHOLE: Self = Self((None, None));

    /// Whether the edge covers the whole span.
    fn is_whole(self) -> bool {
        matches!(self.0, (None, None))
    }

    /// A form over the whole span, over this part of it.
    fn cut(self, b: Bern<T>) -> Bern<T> {
        let (xa, xb) = self.0;
        let b = match xb {
            Some(xb) => b.split_at(xb).0,
            None => b,
        };
        match xa {
            Some(xa) => b.split_at(xb.map_or(xa, |xb| xa / xb)).1,
            None => b,
        }
    }
}

/// **A homogeneous row over a part of a knot span**: its numerator `a` and
/// weight `w`, and their derivatives in the whole span's own parameter.
///
/// Each derivative is taken over the whole span and then cut: the difference
/// of a short stretch's own ends is mostly their rounding, which its length
/// divides. And each is cut before any product is formed of it: a cut widens
/// an enclosure at each degree of the form, and a product's is the sum of
/// its factors'.
struct RowCut<T> {
    a: BVec<T>,
    w: Bern<T>,
    da: BVec<T>,
    dw: Bern<T>,
}

impl<T: Real> RowCut<T> {
    fn of((a, w): (BVec<T>, Bern<T>), part: SpanPart<T>) -> Self {
        let (da, dw) = (a.clone().map(|c| c.derivative()), w.derivative());
        Self {
            a: a.map(|c| part.cut(c)),
            w: part.cut(w),
            da: da.map(|c| part.cut(c)),
            dw: part.cut(dw),
        }
    }

    /// The numerator of the row's derivative over its weight squared.
    fn derivative(&self) -> Option<BVec<T>> {
        Some(bvec_minus(
            &bvec_times(&self.da, &self.w)?,
            &bvec_times(&self.a, &self.dw)?,
        ))
    }
}

/// **How long the row runs from `u0` to `u1` over each knot span, from
/// above** and signed by the way it runs: the part of the span between them
/// times the row's greatest speed on it. `breaks` are the row's knots and
/// `speeds` its speeds on the spans between them ([`RowSpans`]). A
/// span the two do not reach into reads zero.
fn runs_over<T: Real>(breaks: &[T], speeds: &[T], (u0, u1): (T, T)) -> Vec<T> {
    breaks
        .windows(2)
        .zip(speeds)
        .map(|(b, &speed)| {
            let within = |u: T| u.max(b[0]).min(b[1]);
            (within(u1) - within(u0)) * speed
        })
        .collect()
}

/// **Whether a stretch `x` metres long at an end of the edge is read for
/// itself**: everywhere but where it is shown within the band. A choice
/// ([`geom_core::k_stats::choose`], ledger row F68), since both answers are
/// sound where it is ([`spans_within`]); a tie reads it.
fn kept<T: Decide>(x: T, band: Band) -> bool {
    use geom_core::k_stats::Pick;
    let over = Margin::of(x - band.zero_width().at());
    match geom_core::k_stats::choose(ContactRead::RowSpanKept, over, "F68") {
        Pick::Positive | Pick::Tie => true,
        Pick::Negative => false,
    }
}

/// **The knot spans the edge `[ua, ub]` is read over**, first and last, and
/// where in each of those two it is read from and to, as fractions of the
/// span (`None` at its knots). Two lengths along the row place it: a
/// span is left out where the edge runs within the band from its own end to
/// the span's far knot, and is read from its near knot where what of it lies
/// outside the edge is within the band. Both are bounds from above
/// ([`runs_over`]), so nothing longer than the band is left out or added.
///
/// **A length not shown within the band is read as it stands** ([`kept`]).
/// A knot is no feature of the row, and where the edge ends beside one is
/// no question of its faces: reading a short stretch can hide no turn of
/// theirs, and leaving one out can hide only what lies within the band of
/// the edge's end.
///
/// # Errors
///
/// An edge not decided to run past the band along the row
/// ([`ContactRead::RowSpan`]), and one every span of which is left out.
fn spans_within<T: Decide>(
    breaks: &[T],
    speeds: &[T],
    (ua, ub): (T, T),
    band: Band,
) -> Result<[(usize, Option<T>); 2], Indeterminate> {
    use geom_core::Sign;
    let unread = || crate::dihedral_side::unread(ContactRead::RowSpan, band);
    let inside = runs_over(breaks, speeds, (ua, ub));
    let whole = inside.iter().fold(T::zero(), |sum, &x| sum + x);
    if crate::dihedral::decide(ContactRead::RowSpan, Margin::of(whole), band)
        .map_err(Escalation::erased)?
        != Sign::Positive
    {
        return Err(unread());
    }
    // The first span, in `order`, that the edge runs past the band to.
    let reached = |order: &mut dyn Iterator<Item = usize>| {
        let mut run = T::zero();
        for j in order {
            run = run + inside[j];
            if kept(run, band) {
                return Ok(j);
            }
        }
        Err(unread())
    };
    let first = reached(&mut (0..inside.len()))?;
    let last = reached(&mut (0..inside.len()).rev())?;
    if first > last {
        return Err(unread());
    }
    // How much of span `j`, a parameter, lies outside the edge before `ua`
    // and after `ub`.
    let before = |j: usize| (ua - breaks[j]).max(T::zero());
    let after = |j: usize| (breaks[j + 1] - ub).max(T::zero());
    let fraction = |j: usize, x: T| x / (breaks[j + 1] - breaks[j]);
    let start = kept(before(first) * speeds[first], band).then(|| fraction(first, before(first)));
    let end = kept(after(last) * speeds[last], band).then(|| fraction(last, ub - breaks[last]));
    Ok([(first, start), (last, end)])
}

/// **A row's nonempty knot spans, each with the row's greatest speed on
/// it**, in metres per unit of its parameter: the one place an edge along
/// a spline carrier, or along a row of a spline chart, is told which of
/// them it runs over.
struct RowSpans<T> {
    breaks: Vec<T>,
    last: Vec<usize>,
    speeds: Vec<T>,
}

/// A knot span an edge enters: its place among the row's nonempty spans
/// (`index`), the knot index `last` it starts at, the `part` of it the
/// edge covers, in its own `[0, 1]`, and that part's ends on the row's
/// parameter.
struct EnteredSpan<T> {
    index: usize,
    last: usize,
    part: SpanPart<T>,
    from: T,
    to: T,
}

impl<T: Decide> RowSpans<T> {
    /// The spans of `row` ([`geom::NurbsCurve3::span_speed_upper_bounds`]).
    /// `None` where its degree is past that bound's.
    fn of(row: &geom::NurbsCurve3<T>) -> Option<Self> {
        let knots = row.knot_values();
        let speeds = row.span_speed_upper_bounds()?;
        Some(Self {
            breaks: knots.breakpoints().collect(),
            last: span_indices(knots),
            speeds: speeds.into_iter().map(|(_, speed)| speed).collect(),
        })
    }

    /// How long the row runs from `u0` to `u1`, from above and signed by
    /// the way it runs ([`runs_over`]).
    fn length(&self, ends: (T, T)) -> T {
        runs_over(&self.breaks, &self.speeds, ends)
            .into_iter()
            .fold(T::zero(), |sum, x| sum + x)
    }

    /// The spans the edge `(ua, ub)` is read over ([`spans_within`]), in
    /// order.
    ///
    /// # Errors
    ///
    /// [`spans_within`]'s.
    fn entered(&self, (ua, ub): (T, T), band: Band) -> Result<Vec<EnteredSpan<T>>, Indeterminate> {
        let [(first, start), (last, end)] =
            spans_within(&self.breaks, &self.speeds, (ua, ub), band)?;
        Ok((first..=last)
            .map(|index| {
                let (b0, b1) = (self.breaks[index], self.breaks[index + 1]);
                let xa = start.filter(|_| index == first);
                let xb = end.filter(|_| index == last);
                EnteredSpan {
                    index,
                    last: self.last[index],
                    part: SpanPart((xa, xb)),
                    from: xa.map_or(b0, |xa| b0 + (b1 - b0) * xa),
                    to: xb.map_or(b1, |xb| b0 + (b1 - b0) * xb),
                }
            })
            .collect())
    }
}

/// One knot span of a spline carrier: its homogeneous row and the map
/// from its own parameter to the carrier's.
type SpanPiece<T> = (Homogeneous<T>, ParamMap<T>);

/// **A spline carrier over `(t0, t1)`, one piece per knot span the edge
/// runs over** ([`RowSpans::entered`], the rule a row of a chart is read
/// by): each span's homogeneous point `x` and weight `q` in Bernstein
/// form restricted to the edge, and `d = x′q − xq′`, a positive multiple
/// of the carrier's derivative on the span (its weight positive), so its
/// tangent along the carrier's own direction, as a conic's is. A span is
/// read on its own, so a knot of any multiplicity between two spans is a
/// cut between two pieces and never crossed by one. `None` where a span's
/// row or its speed is not formed; an error where the edge is not decided to
/// run past the band along the carrier, or a cut's place is not.
fn nurbs_pieces<T: Decide>(
    curve: &geom::NurbsCurve3<T>,
    edge: (T, T),
    band: Band,
) -> Result<Option<Vec<SpanPiece<T>>>, Indeterminate> {
    let Some(spans) = RowSpans::of(curve) else {
        return Ok(None);
    };
    let (knots, net) = (curve.knot_values(), homogeneous_net(curve));
    Ok(spans
        .entered(edge, band)?
        .into_iter()
        .map(|span| {
            let row = span_row(knots, &net, span.last)?;
            let h = Homogeneous::over(row, span.part)?;
            Some((h, ParamMap::Affine(span.from, span.to)))
        })
        .collect())
}

/// Each knot span of a spline carrier whole, its homogeneous row.
fn nurbs_rows<T: Decide>(curve: &geom::NurbsCurve3<T>) -> Option<Vec<HomogeneousSpan<T>>> {
    spans_whole(curve.knot_values(), &homogeneous_net(curve))
}

/// A spline's homogeneous point and weight on one knot span.
type HomogeneousSpan<T> = (BVec<T>, Bern<T>);

/// The homogeneous net `net` over each nonempty span of `knots`, whole.
fn spans_whole<T: Decide>(
    knots: &geom_core::spline::Knots<T>,
    net: &[[T; 4]],
) -> Option<Vec<HomogeneousSpan<T>>> {
    span_indices(knots)
        .into_iter()
        .map(|k| span_row(knots, net, k))
        .collect()
}

/// A spline carrier's control net as homogeneous points `(w·P, w)`.
fn homogeneous_net<T: Real>(curve: &geom::NurbsCurve3<T>) -> Vec<[T; 4]> {
    curve
        .control()
        .iter()
        .zip(curve.weights())
        .map(|(q, &w)| [q.x * w, q.y * w, q.z * w, w])
        .collect()
}

/// Every knot span of a spline carrier whole, one piece each: a hull
/// over them bounds the carrier's over any part of it.
fn nurbs_spans_whole<T: Decide>(curve: &geom::NurbsCurve3<T>) -> Option<Vec<Homogeneous<T>>> {
    nurbs_rows(curve)?
        .into_iter()
        .map(Homogeneous::of)
        .collect()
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
/// (`geom_brep::ContactRead::Meridian`, one decision on the greatest of the four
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
    match crate::dihedral::decide_magnitude(ContactRead::Meridian, Margin::of(departure), band)
        .map_err(Escalation::erased)?
    {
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
/// ends' heights along the axis from the apex (`geom_brep::ContactRead::RulingApex`)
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
        let decided = crate::dihedral::decide_reported(
            ContactRead::RulingApex,
            Margin::of((p - apex).dot(axis)),
            band,
        )
        .map_err(Escalation::erased)?;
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
/// `q` cancel. On a line, each cone's arm along the ruling ([`Ruling`]);
/// on a spline carrier (`spline`), each cone's parallel radius
/// ([`Parallel`]).
///
/// # Errors
///
/// [`along`]'s.
fn gradient_piece<T: Decide>(
    origin: u32,
    map: ParamMap<T>,
    [(plus, f1), (minus, f2)]: [(&Surface<T>, Field<T>); 2],
    (h, spline): (&Homogeneous<T>, bool),
    band: Band,
) -> Result<Option<Piece<T>>, Indeterminate> {
    let (Some(a1), Some(a2)) = (along(plus, f1, h, band)?, along(minus, f2, h, band)?) else {
        return Ok(None);
    };
    let (g1, g2) = (&a1.gradient, &a2.gradient);
    let formed = || -> Option<Piece<T>> {
        let sine = bvec_dot(&bvec_cross(g1, g2)?, &h.d)?;
        let run = bvec_dot(&h.d, &h.d)?;
        let regular = if spline {
            Regular::decide(&run, &[], &h.q, band)
        } else {
            Regular::ByConstruction
        };
        let down = vec![bvec_dot(g1, g1)?, bvec_dot(g2, g2)?, run];
        let mut piece = Piece::first(origin, map, sine, (Vec::new(), down), regular);
        if spline {
            for face in [plus, minus] {
                if let Surface::Cone { frame, .. } = face {
                    let axis = (frame.origin(), frame.axis());
                    piece.parallels.push(Parallel::along(axis, h)?);
                }
            }
        }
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
/// its values at the two ends. Held over the greater of the two
/// ([`crate::curvature_arm::ruling_arm`]).
fn ruling<T: Decide>(cone: &Surface<T>, h: &Homogeneous<T>, apex: Option<End>) -> Ruling<T> {
    let last = h.x[0].0.len() - 1;
    let end = |k: usize| geom_core::Point3::new(h.x[0].0[k], h.x[1].0[k], h.x[2].0[k]);
    let (arm, [a, b]) = crate::curvature_arm::ruling_arm(cone, [end(0), end(last)]);
    Ruling {
        scale: Bern::line(a, b),
        arm,
        apex,
    }
}

/// **The cover of two analytic faces along a line, a conic or a spline
/// carrier** over `(t0, t1)` (module docs): a line's span whole, a
/// conic's in [`CONIC_PIECES`] equal cuts of its angle (a span of at most
/// a turn), a spline's one piece per knot span ([`nurbs_pieces`]).
/// `None` where a face has no polynomial gradient, a piece's product is
/// not formed, or the carrier is none of these; an error where a face's
/// field ([`field`]) or a cone's side of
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
            let piece = gradient_piece(0, ParamMap::Affine(t0, t1), faces, (&h, false), band)?;
            return Ok(piece.map(|p| vec![p]));
        }
        if let Curve3::Nurbs(curve) = carrier {
            let Some(spans) = nurbs_pieces(curve, (t0, t1), band)? else {
                return Ok(None);
            };
            let pieces = spans
                .into_iter()
                .enumerate()
                .map(|(j, (h, map))| {
                    gradient_piece(
                        u32::try_from(j).unwrap_or(u32::MAX),
                        map,
                        faces,
                        (&h, true),
                        band,
                    )
                })
                .collect::<Result<Vec<_>, _>>()?;
            return Ok(pieces.into_iter().collect());
        }
        let Some(conic) = carrier.conic() else {
            return Ok(None);
        };
        let n = T::integer(CONIC_PIECES);
        let pieces = (0..CONIC_PIECES)
            .map(|j| {
                let at = |k: u32| t0 + (t1 - t0) * (T::integer(k) / n);
                let (h, map) = conic_piece(conic, (at(j), at(j + 1)));
                gradient_piece(j, map, faces, (&h, false), band)
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(pieces.into_iter().collect())
    };
    read().transpose()
}

/// **Whether the identity means reaches two analytic faces along
/// `carrier`**: both faces have a polynomial gradient and the carrier is
/// a line, a conic or a spline.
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
            Curve3::Line(_) | Curve3::Circle(_) | Curve3::Ellipse(_) | Curve3::Nurbs(_)
        )
}

/// **How far `carrier` keeps from a cone's axis over `(t0, t1)`**, from
/// below and from above: the carrier's distance from the axis through
/// `apex` along the unit `axis`, bounded on the carrier's own pieces (a
/// line's span whole, a conic's [`CONIC_PIECES`] cuts, a spline's every
/// knot span whole, which holds the span's) by the hulls of its square's
/// numerator and denominator. `None` for a carrier that is none of these.
pub(crate) fn parallel_radii_along<T: Decide>(
    (apex, axis): (geom_core::Point3<T>, Vec3<T>),
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
) -> Option<(T, T)> {
    let pieces: Vec<Homogeneous<T>> = if let Curve3::Line(_) = carrier {
        vec![line_piece(carrier, (t0, t1))]
    } else if let Curve3::Nurbs(curve) = carrier {
        nurbs_spans_whole(curve)?
    } else {
        let conic = carrier.conic()?;
        let n = T::integer(CONIC_PIECES);
        let at = |k: u32| t0 + (t1 - t0) * (T::integer(k) / n);
        (0..CONIC_PIECES)
            .map(|j| conic_piece(conic, (at(j), at(j + 1))).0)
            .collect()
    };
    pieces
        .iter()
        .map(|h| Some(Parallel::along((apex, axis), h)?.bounds()))
        .collect::<Option<Vec<_>>>()?
        .into_iter()
        .reduce(|(lo, hi), (l, h)| (lo.min(l), hi.max(h)))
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

    /// The control points and weights `(P, w)` of the `v`-start row as the
    /// chart holds them, along `u`.
    fn held_row(&self) -> impl Iterator<Item = [T; 4]> {
        let nv = self.chart.control_counts().1;
        let row = self.chart.control().iter().step_by(nv);
        row.zip(self.chart.weights().iter().step_by(nv))
            .map(|(p, &w)| [p.x, p.y, p.z, w])
    }

    /// The `v`-start row as a curve.
    fn row_curve(&self) -> Option<geom::NurbsCurve3<T>> {
        let nv = self.chart.control_counts().1;
        geom::NurbsCurve3::new(
            self.chart.knot_values_u().clone(),
            self.chart.control().iter().step_by(nv).copied().collect(),
            self.chart.weights().iter().step_by(nv).copied().collect(),
        )
        .ok()
    }

    /// Whether `other`'s `v`-start row is this one's, value for value:
    /// one `u` knot structure, its knots one up to a shift (a reversed
    /// chart's are negated), one row net and weights, read as held and not
    /// as products, which an enclosure forms wide. Each value is read
    /// on the value channel ([`geom_core::SpanLocate::same_structure`]),
    /// one point each and the same real: the identity is a premise of the
    /// reading, which a dual or a symbolic build reads as its base does
    /// (DUAL-DESIGN DL3), and the contact class is then derived at this
    /// scalar. An enclosure wider than a point is never read as one value,
    /// so two rows held in such enclosures read no identity.
    fn same_row(&self, other: &Self) -> bool {
        let (a, b) = (self.chart.knot_values_u(), other.chart.knot_values_u());
        let same = |x: T, y: T| match (x.point_value(), y.point_value()) { (Some(a), Some(b)) => a == b, _ => false };
        let (a0, b0) = (a.values()[0], b.values()[0]);
        a.structure() == b.structure()
            && a.values()
                .iter()
                .zip(b.values())
                .all(|(&x, &y)| same(x - a0, y - b0))
            && self
                .held_row()
                .zip(other.held_row())
                .all(|(p, q)| p.into_iter().zip(q).all(|(x, y)| same(x, y)))
    }
}

/// A span's sine, with the forms over its norms above and below, and
/// the squares of the numerators those norms are of: the row's
/// derivative `tangent` and each chart's normal along it.
struct Forms<T> {
    sine: Bern<T>,
    up: Vec<Bern<T>>,
    down: Vec<Bern<T>>,
    tangent: Bern<T>,
    normals: Vec<Bern<T>>,
}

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
/// its `v`-start ([`Posed`]) and its `u` increases with the edge's
/// parameter `t = (u − at0) / rate`.
struct PosedRow<T: Real> {
    row: Posed<T>,
    at0: T,
    rate: T,
    /// The direction `D` the wall leaves the edge in, over each of the
    /// row's knot spans: the chart's derivative across the row, its
    /// numerator over the row's weight squared. How the row itself runs is
    /// not kept, since it is never read as the edge's (module docs).
    leaves: Vec<BVec<T>>,
    /// The row's weight over each of its knot spans.
    weights: Vec<Bern<T>>,
}

impl<T: Decide> PosedRow<T> {
    /// `chart` along `image`, or `None` where the image is no iso line
    /// along a domain side of it, or a product is past the degree it is
    /// exact at.
    ///
    /// # Errors
    ///
    /// Which way the image runs along the row, in band
    /// ([`ContactRead::RowWay`]), read as the length the edge runs along it.
    fn of(
        chart: &geom::NurbsSurface<T>,
        image: &crate::Pcurve<T>,
        (t0, t1): (T, T),
        band: Band,
    ) -> Option<Result<Self, Indeterminate>> {
        let crate::Pcurve::IsoLine { at0, rate, .. } = *image else {
            return None;
        };
        let Posed { chart, flips } = Posed::of(chart, image)?;
        let row = Posed { chart, flips };
        let RowSpans { breaks, speeds, .. } = RowSpans::of(&row.row_curve()?)?;
        let Posed { chart, flips } = row;
        let run = run_between(&breaks, &speeds, (at0 + rate * t0, at0 + rate * t1));
        let way = match crate::dihedral::decide_nonzero(ContactRead::RowWay, Margin::of(run), band)
        {
            Ok(way) => way,
            Err(cause) => return Some(Err(cause.erased())),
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
        let row = Posed {
            chart,
            flips: flips != backwards,
        };
        let knots = row.chart.knot_values_u();
        let on = spans_whole(knots, &row.row(0))?;
        let next = spans_whole(knots, &row.row(1))?;
        let leaves = on
            .iter()
            .zip(&next)
            .map(|((a0, w0), (a1, w1))| {
                Some(bvec_minus(&bvec_times(a1, w0)?, &bvec_times(a0, w1)?))
            })
            .collect::<Option<_>>()?;
        Some(Ok(Self {
            row,
            at0,
            rate,
            leaves,
            weights: on.into_iter().map(|(_, w)| w).collect(),
        }))
    }

    /// The row's breakpoints on the edge's parameter, increasing.
    fn breaks(&self) -> Vec<T> {
        self.row
            .chart
            .knot_values_u()
            .breakpoints()
            .map(|u| (u - self.at0) / self.rate)
            .collect()
    }
}

/// **How long a curve runs from `from` to `to`, from above** and signed by
/// the way it runs: the part of each span between them, `breaks` its
/// breakpoints, times its greatest speed there (`speeds`). Past its ends a
/// curve is measured at its end spans' speeds, where [`runs_over`] reads
/// nothing.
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
    /// How long the edge is in the parameter `tangent` is a derivative by.
    edges: T,
}

impl<T: Decide> EdgeSpans<T> {
    /// Where the length of the edge from `from` to `to`, signed, lies
    /// against the band ([`ContactRead::RowSpan`]).
    fn place(&self, from: T, to: T, band: Band) -> Result<geom_core::Sign, Indeterminate> {
        let run = run_between(&self.breaks, &self.speeds, (from, to));
        crate::dihedral::decide(ContactRead::RowSpan, Margin::of(run), band)
            .map_err(Escalation::erased)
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
                        edges: t1 - t0,
                    }],
                })
            }
            Curve3::Nurbs(curve) => Self::of_spline(curve, t1 - t0),
            _ => None,
        }
    }

    /// A spline's own polynomials, one on each of its knot spans.
    fn of_spline(curve: &geom::NurbsCurve3<T>, edge: T) -> Option<Self> {
        let RowSpans { breaks, speeds, .. } = RowSpans::of(curve)?;
        let spans = nurbs_rows(curve)?
            .into_iter()
            .zip(breaks.windows(2))
            .map(|(point, ends)| {
                let tangent = RowCut::of(point.clone(), SpanPart::WHOLE).derivative()?;
                Some(EdgeSpan {
                    point,
                    tangent,
                    edges: edge / (ends[1] - ends[0]),
                })
            })
            .collect::<Option<_>>()?;
        Some(Self {
            breaks,
            speeds,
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
    /// The end of the edge whose place it is one of ([`cuts_along`]).
    vertex: Option<End>,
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
            vertex: None,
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
/// curve inside the edge is passed over, however short. Where several of one curve lie
/// together within the band ([`gathered`]), each is one cut with the
/// other curves' of the same place in the run, counted from the run's
/// start, or from its end where the curves end there. Where the curves have
/// not as many each, no one breakpoint of one is another's, and the cut is
/// open ([`stretches`]).
///
/// `curves` ends with the edge's own two ends. **Where such a run holds one
/// of them, each of its cuts is marked with it** (`vertex`): the run is
/// decided within the band end to end, so it is at the edge's vertex.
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
        // many breakpoints as any. A run that holds both ends of the edge
        // lines up by its starts, which the edge run the other way would
        // not; that edge is no longer than the band or so, and its images'
        // certificates refuse it before it is read here.
        let starting = held.iter().all(|h| h.1 == 0 || level(h));
        let ending = held.iter().all(|h| ends(h) || level(h));
        if cut.open || most == 1 || !(starting || ending) {
            let open = cut.open || most != 1;
            cuts.push(Cut { open, ..cut });
            continue;
        }
        let vertex = cut
            .of
            .last()
            .copied()
            .flatten()
            .map(|(first, _)| if first == 0 { End::Start } else { End::Finish });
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
                vertex,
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
///
/// **A stretch decided to lie within the band of an end is the vertex's, and
/// is not read** (C7: an edge's ends are its vertices, and not part of it).
/// It is measured from the end to the stretch's far side, so of several
/// short ones in a row only those that end within the band are left out; in
/// band the cut is open. The stretch past it is then the one at the end,
/// where a crease that closes is read one order down ([`end_read`]). An
/// arc rim's spans are placed by the same rule ([`spans_within`]). Every other
/// stretch is read, however short: a wall can turn as far over a short one
/// as over a long one.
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
/// ([`ContactRead::RowPairings`]). An edge that its two vertices leave
/// nothing of between them has no stretch, and an empty cover is no class
/// ([`decide_cover`]).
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
                    .ok_or_else(|| crate::dihedral_side::unread(ContactRead::RowPairings, band))?,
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
        if cut.vertex.is_some() && cut.vertex == next.vertex {
            continue;
        }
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
            parts: parts.ok_or_else(|| crate::dihedral_side::unread(ContactRead::RowSpan, band))?,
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
/// `None` where an image is no iso line along a domain side of its chart
/// (an arc rim is [`rim_cover`]'s), or the carrier is neither a line nor a
/// spline.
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
/// ([`ContactRead::RowOnPlane`]).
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
        Partner::Row(minus) => plus.row.flips != minus.row.flips,
        Partner::Plane { plus: first, .. } => plus.row.flips != *first,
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
            let gap = Margin::of(lo.abs().max(hi.abs()) / least).hull_bound();
            // question-mark: not-a-search — every stretch of the edge must lie on the plane.
            if crate::dihedral::decide_magnitude(ContactRead::RowOnPlane, gap, band)
                .map_err(Escalation::erased)?
                != geom_core::k_stats::Magnitude::Zero
            {
                return Err(crate::dihedral_side::unread(ContactRead::RowOnPlane, band));
            }
        }
        let along = stretch.restrict_vec(0, &on_edge.tangent);
        let leaves = |k: usize| {
            let row = rows[k];
            stretch.restrict_vec(k + 1, &row.leaves[stretch.parts[k + 1].0])
        };
        // `None` past the degree a product is exact at.
        let formed = || -> Option<Forms<T>> {
            let d_plus = leaves(0);
            let n_plus = bvec_cross(&along, &d_plus)?;
            let tangent = bvec_dot(&along, &along)?;
            let normal = bvec_dot(&n_plus, &n_plus)?;
            Some(match &partner {
                Partner::Row(_) => {
                    let d_minus = leaves(1);
                    let n_minus = bvec_cross(&along, &d_minus)?;
                    let other = bvec_dot(&n_minus, &n_minus)?;
                    Forms {
                        sine: bvec_dot(&along, &bvec_cross(&d_plus, &d_minus)?)?,
                        up: vec![tangent.clone()],
                        down: vec![normal.clone(), other.clone()],
                        tangent,
                        normals: vec![normal, other],
                    }
                }
                Partner::Plane { normal: n, .. } => Forms {
                    sine: bvec_dot(&bvec_cross(&n_plus, &bvec_const(*n))?, &along)?,
                    up: Vec::new(),
                    down: vec![normal.clone(), tangent.clone()],
                    tangent,
                    normals: vec![normal],
                },
            })
        };
        let forms =
            formed().ok_or_else(|| crate::dihedral_side::unread(ContactRead::Crossing, band))?;
        let sine = if flip {
            forms.sine.scaled(-T::one())
        } else {
            forms.sine
        };
        // The edge's curve has a direction on the stretch, and each wall
        // leaves it, each over its own weight there.
        let weights: Vec<Bern<T>> = rows
            .iter()
            .enumerate()
            .map(|(k, row)| stretch.restrict(k + 1, &row.weights[stretch.parts[k + 1].0]))
            .collect();
        let regular = Regular::about(
            (&forms.tangent, on_edge.edges),
            &forms.normals.iter().zip(&weights).collect::<Vec<_>>(),
            &stretch.restrict(0, &on_edge.point.1),
            band,
        );
        let map = ParamMap::Affine(stretch.ends.0, stretch.ends.1);
        let origin = u32::try_from(index).unwrap_or(u32::MAX);
        pieces.push(Piece {
            open: stretch.open,
            ..Piece::first(origin, map, sine, (forms.up, forms.down), regular)
        });
    }
    Ok(pieces)
}

// ---------------------------------------------------------------------
// An arc rim of both faces' spline charts
// ---------------------------------------------------------------------

/// **The cover of an arc rim of two spline walls** over the edge's span
/// `(t0, t1)` (module docs), read off the row the two charts hold alike: each face's chart posed so the row is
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
/// `None` where an image is no iso row ([`RowRun`]) along a domain side of its chart,
/// or the two rows are not one net.
///
/// # Errors
///
/// Where the edge is not decided to run past the band along the row
/// ([`ContactRead::RowWay`]), or a knot span's place against its ends is in
/// band ([`ContactRead::RowSpan`]).
fn rim_cover<T: Decide>(
    [(plus, image_plus), (minus, image_minus)]: [(&geom::NurbsSurface<T>, &crate::Pcurve<T>); 2],
    (t0, t1): (T, T),
    band: Band,
) -> Option<Result<Vec<Piece<T>>, Indeterminate>> {
    let (run, _) = (RowRun::of(image_plus)?, RowRun::of(image_minus)?);
    // One chart on one side of its domain for both faces is a face against
    // itself across its own seam: each side's material lies past a
    // different end of the chart, which no one row's net holds.
    if core::ptr::eq(plus, minus)
        && crate::description::domain_side(plus, image_plus)
            == crate::description::domain_side(minus, image_minus)
    {
        return None;
    }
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
    Some(rim_pieces(
        &posed_plus,
        RimPartner::Row(&posed_minus),
        run,
        (t0, t1),
        band,
    ))
}

/// **What the row's chart meets across the edge**: the other face's
/// chart holding the same row (`Row`), or a plane (`Plane`, its normal,
/// and whether it is the edge's plus face).
enum RimPartner<'a, T: Real> {
    Row(&'a Posed<T>),
    Plane {
        normal: Vec3<T>,
        origin: Vec3<T>,
        plus: bool,
    },
}

/// **The cover of a spline wall's arc rim against a plane** over the edge's
/// span `(t0, t1)`: the wall's chart posed so the row is its `v`-start
/// ([`Posed`]), and on each knot span of the row within the edge
/// `(N × n)·B′` over `|N|·|B′|`, `N = Bn × Dn` the chart normal's
/// numerator along the row and `n` the plane's unit normal (`normal`),
/// the plus face's where `plane_plus`. A plane's normal is one vector
/// everywhere, so this is the dihedral's sine at the wall's own points of
/// the edge, where the row is decided within the band of the plane on
/// each knot span (`geom_brep::ContactRead::RowOnPlane`), so the plane holds them
/// within the band too.
///
/// `None` where the image is no iso row ([`RowRun`]) along a domain side of the
/// wall's chart.
///
/// # Errors
///
/// As [`rim_cover`], and where a knot span of the row is not decided on
/// the plane.
fn rim_plane_cover<T: Decide>(
    (chart, image): (&geom::NurbsSurface<T>, &crate::Pcurve<T>),
    (normal, origin): (Vec3<T>, geom_core::Point3<T>),
    plane_plus: bool,
    span: (T, T),
    band: Band,
) -> Option<Result<Vec<Piece<T>>, Indeterminate>> {
    let run = RowRun::of(image)?;
    let posed = Posed::of(chart, image)?;
    Some(rim_pieces(
        &posed,
        RimPartner::Plane {
            normal,
            origin: Vec3::new(origin.x, origin.y, origin.z),
            plus: plane_plus,
        },
        run,
        span,
        band,
    ))
}

fn rim_pieces<T: Decide>(
    plus: &Posed<T>,
    partner: RimPartner<'_, T>,
    run: RowRun<'_, T>,
    (t0, t1): (T, T),
    band: Band,
) -> Result<Vec<Piece<T>>, Indeterminate> {
    let knots = plus.chart.knot_values_u();
    let unread = || crate::dihedral_side::unread(ContactRead::Crossing, band);
    let plus_rows = [plus.row(0), plus.row(1)];
    let spans = plus
        .row_curve()
        .and_then(|row| RowSpans::of(&row))
        .ok_or_else(|| crate::dihedral_side::unread(ContactRead::RowWay, band))?;
    // Which way the edge runs along the row, read as the length it runs.
    let ends = (run.at(t0), run.at(t1));
    let way =
        crate::dihedral::decide_nonzero(ContactRead::RowWay, Margin::of(spans.length(ends)), band)
            .map_err(Escalation::erased)?;
    // The sine is read as `(N₊ × N₋)·C′`: the posed charts' normals
    // turned back to the faces' own, and `C′` along the carrier. A plane
    // that is the plus face swaps the order.
    let negated = match &partner {
        RimPartner::Row(minus) => plus.flips != minus.flips,
        RimPartner::Plane { plus: first, .. } => plus.flips != *first,
    };
    let flip = matches!(way, NonzeroSign::Negative) != negated;
    let (ua, ub) = match way {
        NonzeroSign::Positive => ends,
        NonzeroSign::Negative => (ends.1, ends.0),
    };
    /// The partner as each span reads it.
    enum Across<T: Real> {
        /// The other chart's two rows.
        Rows([Vec<[T; 4]>; 2]),
        Normal(Vec3<T>, Vec3<T>),
    }
    let across_side = match &partner {
        RimPartner::Row(minus) => Across::Rows([minus.row(0), minus.row(1)]),
        RimPartner::Plane { normal, origin, .. } => Across::Normal(*normal, *origin),
    };
    let mut pieces = Vec::new();
    for span in spans.entered((ua, ub), band)? {
        // A net row over the whole span, and over the edge's part of it.
        let read = |net: &[[T; 4]]| span_row(knots, net, span.last).ok_or_else(unread);
        let whole = [read(&plus_rows[0])?, read(&plus_rows[1])?];
        let whole_minus = match &across_side {
            Across::Rows([r0, r1]) => Some([read(r0)?, read(r1)?]),
            Across::Normal(..) => None,
        };
        let over = |part: SpanPart<T>| {
            let cut = |row: &(BVec<T>, Bern<T>)| RowCut::of(row.clone(), part);
            (
                [cut(&whole[0]), cut(&whole[1])],
                whole_minus.as_ref().map(|m| [cut(&m[0]), cut(&m[1])]),
            )
        };
        let rows = over(span.part);
        if let Across::Normal(normal, origin) = &across_side {
            // The row on the plane: its distance `(a − w·o)·n / w`,
            // bounded over the span by its numerator's hull over the
            // least weight.
            let row = &rows.0[0];
            let off = bvec_dot_const(&bvec_minus(&row.a, &bvec_along(*origin, &row.w)), *normal);
            let ((lo, hi), (least, _)) = (off.hull(), row.w.hull());
            let gap = lo.abs().max(hi.abs()) / least;
            let gap = Margin::of(gap).hull_bound();
            // question-mark: not-a-search — every span of the row must lie on the plane.
            if crate::dihedral::decide_magnitude(ContactRead::RowOnPlane, gap, band)
                .map_err(Escalation::erased)?
                != geom_core::k_stats::Magnitude::Zero
            {
                return Err(crate::dihedral_side::unread(ContactRead::RowOnPlane, band));
            }
        }
        // The span's forms, `None` past the degree a product is exact at.
        let formed = |(plus, minus): &([RowCut<T>; 2], Option<[RowCut<T>; 2]>)| {
            let bn = plus[0].derivative()?;
            let across = |[r0, r1]: &[RowCut<T>; 2]| {
                Some(bvec_minus(
                    &bvec_times(&r1.a, &r0.w)?,
                    &bvec_times(&r0.a, &r1.w)?,
                ))
            };
            let dp = across(plus)?;
            let cp = bvec_cross(&bn, &dp)?;
            let tangent = bvec_dot(&bn, &bn)?;
            let normal = bvec_dot(&cp, &cp)?;
            Some(match (&across_side, minus) {
                (Across::Rows(_), Some(minus)) => {
                    let dm = across(minus)?;
                    let cm = bvec_cross(&bn, &dm)?;
                    let other = bvec_dot(&cm, &cm)?;
                    Forms {
                        sine: bvec_dot(&bn, &bvec_cross(&dp, &dm)?)?,
                        up: vec![tangent.clone()],
                        down: vec![normal.clone(), other.clone()],
                        tangent,
                        normals: vec![normal, other],
                    }
                }
                // `(N × n)·B′` with `N = B′ × D` the row's chart normal and
                // `n` the plane's unit normal, over `|N|·|B′|`.
                (Across::Rows(_), None) => unreachable!("a row partner's rows are read"),
                (Across::Normal(n, _), _) => Forms {
                    sine: bvec_dot(&bvec_cross(&cp, &bvec_const(*n))?, &bn)?,
                    up: Vec::new(),
                    down: vec![normal.clone(), tangent.clone()],
                    tangent,
                    normals: vec![normal],
                },
            })
        };
        let part = formed(&rows).ok_or_else(unread)?;
        // Asked of the span whole: a polynomial is identically zero on a
        // part of it only where it is on all of it.
        let regular = |f: &Forms<T>| Regular::decide(&f.tangent, &f.normals, &whole[0].1, band);
        let regular = if span.part.is_whole() {
            regular(&part)
        } else {
            regular(&formed(&over(SpanPart::WHOLE)).ok_or_else(unread)?)
        };
        let Forms { sine, up, down, .. } = part;
        let sine = if flip { sine.scaled(-T::one()) } else { sine };
        pieces.push(Piece::first(
            u32::try_from(span.index).unwrap_or(u32::MAX),
            run.map((span.from, span.to)),
            sine,
            (up, down),
            regular,
        ));
    }
    Ok(pieces)
}

// ---------------------------------------------------------------------
// The reader
// ---------------------------------------------------------------------

/// A spline face's chart with its certified image of the edge: that the
/// face holds the edge's curve within the band, at the edge's own
/// parameter, is what the reading of its row stands on.
type Wall<'a, T> = (
    &'a geom::NurbsSurface<T>,
    &'a crate::pcurve_cache::PcurveCache<T>,
);

/// **A face's image of the edge**, on the carrier's own parameter: its
/// certificate, or a curve on the chart that nothing certified.
#[derive(Clone, Copy)]
pub(crate) enum EdgeImage<'a, T: Real> {
    Held(&'a crate::pcurve_cache::PcurveCache<T>),
    Derived(&'a crate::Pcurve<T>),
}

impl<'a, T: Real> EdgeImage<'a, T> {
    fn pcurve(self) -> &'a crate::Pcurve<T> {
        match self {
            Self::Held(held) => held.pcurve(),
            Self::Derived(pcurve) => pcurve,
        }
    }

    /// Whether the face holds the edge as an arc rim of its chart.
    fn is_arc_rim(self) -> bool {
        matches!(self.pcurve(), crate::Pcurve::IsoArc { .. })
    }
}

/// A spline face as a [`Wall`], where a certificate holds its image.
fn wall<'a, T: Real>(face: &'a Surface<T>, image: Option<EdgeImage<'a, T>>) -> Option<Wall<'a, T>> {
    match image? {
        EdgeImage::Held(held) => Some((face.spline_chart()?, held)),
        EdgeImage::Derived(_) => None,
    }
}

/// [`contact_along`] of two faces whose images are all certified.
pub(crate) fn contact_over<T: Decide>(
    faces: [(&Surface<T>, Option<&crate::pcurve_cache::PcurveCache<T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arms: ContactArms<T>,
    band: Band,
) -> Option<Result<Contact<T>, Indeterminate>> {
    let faces = faces.map(|(face, image)| (face, image.map(EdgeImage::Held)));
    contact_along(faces, carrier, span, arms, band)
}

/// **The contact of two faces along `carrier` over `span`, by whichever
/// identity means the geometry admits** (module docs): two analytic faces
/// along a line, a conic or a spline carrier, two spline faces each
/// holding the edge as a row of its chart, or a spline face holding it as
/// a row against a plane. `None` where none reaches the edge, whatever its
/// class: there a crease is carried by the turn bound and a tangency is not
/// read.
///
/// A straight or a spline row is read only along a certified image, which
/// its reading stands on ([`Wall`]). An arc rim is read off the walls' own
/// rows and stands on no certificate, so its image may be a derived one.
///
/// Two means also answer `None` where they decide nothing, so the turn
/// bound still carries what it can: a spline carrier's, and an arc row's.
/// A spline carrier between two analytic faces is a fit, on them within
/// its tolerance and not by construction, so a touch along one is no
/// proof (C7) and is `None` too: only its crossings are read. A reading
/// not taken leaves nothing on the record: the turn bound's stands alone.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a spline carrier's or an arc row's reading that is not taken leaves nothing on the record, neither an escalation nor a touch decided and not used, and the turn bound is read in its place; one that is taken is spliced whole"
)]
pub(crate) fn contact_along<T: Decide>(
    faces: [(&Surface<T>, Option<EdgeImage<'_, T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arms: ContactArms<T>,
    band: Band,
) -> Option<Result<Contact<T>, Indeterminate>> {
    let fitted =
        matches!(carrier, Curve3::Nurbs(_)) && conic_reaches([faces[0].0, faces[1].0], carrier);
    let arc = faces
        .iter()
        .any(|&(_, image)| image.is_some_and(EdgeImage::is_arc_rim));
    if !(fitted || arc) {
        return identity_over(faces, carrier, span, arms, band);
    }
    let (read, recording) =
        geom_core::k_stats::detached(|| identity_over(faces, carrier, span, arms, band));
    let answers = match &read {
        None | Some(Err(_)) => false,
        Some(Ok(Contact::Crossing(_) | Contact::Crossings { .. })) => true,
        Some(Ok(Contact::Mixed { sign, .. })) => *sign || !fitted,
        Some(Ok(Contact::Touching)) => !fitted,
    };
    if answers {
        geom_core::k_stats::splice(recording);
        read
    } else {
        None
    }
}

/// [`contact_along`]'s identity means, each as it decides.
fn identity_over<T: Decide>(
    faces: [(&Surface<T>, Option<EdgeImage<'_, T>>); 2],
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
    // One wall's arc rim is the edge's own on both.
    let rim = [image_plus, image_minus]
        .into_iter()
        .flatten()
        .any(EdgeImage::is_arc_rim);
    let along = |face: &Surface<T>, image: Option<EdgeImage<'_, T>>, partner, plane_plus| {
        if rim {
            let row = (face.spline_chart()?, image?.pcurve());
            rim_plane_cover(row, partner, plane_plus, span, band)
        } else {
            plane_cover(wall(face, image)?, partner, plane_plus, carrier, span, band)
        }
    };
    let cover = match (plane(plus), plane(minus)) {
        (None, Some(plane)) => along(plus, image_plus, plane, false)?,
        (Some(plane), None) => along(minus, image_minus, plane, true)?,
        _ if rim => {
            let rows = [
                (plus.spline_chart()?, image_plus?.pcurve()),
                (minus.spline_chart()?, image_minus?.pcurve()),
            ];
            rim_cover(rows, span, band)?
        }
        _ => {
            let walls = [wall(plus, image_plus)?, wall(minus, image_minus)?];
            net_cover(walls, carrier, span, band)?
        }
    };
    Some(cover.and_then(|cover| decide_cover(cover, arms, None, band)))
}

