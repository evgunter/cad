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
//! - **Two analytic faces along a line, a conic or a spline carrier**
//!   ([`conic_first_cut`]): each face's normal field along the carrier
//!   ([`Field`]: its implicit gradient, or with the factor that vanishes
//!   at a chart singularity divided out, a cone's on a ruling and a
//!   spindle's on a meridian), composed with the carrier, written in the
//!   tangent half-angle `s = tan(φ/2)` of the conic's own angle (the
//!   parameter itself on a line, each knot span's own on a spline), is a
//!   polynomial in `s`, so `w` is a trigonometric polynomial of known
//!   degree in the angle (at most 7 for two tori), and over each knot
//!   span of a spline carrier a polynomial, over a power of the weight
//!   where the carrier is rational. Its Bernstein form over a piece of
//!   the edge bounds it there. A spline carrier is a fit, on both faces
//!   within its tolerance and not by construction, so it holds no exact
//!   points of a tangency: only a crossing is taken from it, but of two
//!   planes, and of one surface on both sides, a touch too, which holds
//!   wherever it runs ([`contact_held`]). A spiric or a periodic spline
//!   carrier has no such form, and only one smooth surface on both sides is
//!   read along it.
//! - **A row of both faces' spline charts** ([`net_cover`]): the edge, a
//!   line, a spline or a circle, is one side of each chart's domain. `det(C′, D₊,
//!   D₋)`, each `D` that chart's derivative across its row, is a
//!   polynomial between the breakpoints of the three, bounded there by its
//!   Bernstein coefficients. Along a circle it is one in the half-angle
//!   about each stretch's middle, in which an arc rim's place on its row is
//!   a quotient of two linear functions ([`Bend`]).
//! - **A spline wall's row against a plane** ([`plane_cover`]): the edge
//!   is one side of the wall's chart domain, and the plane's normal `n`
//!   is one vector everywhere, so `(N × n)·C′`, `N = C′ × D`, is the sine
//!   all along the edge, bounded as the row of two charts is.
//!
//! The cover is read piece by piece ([`decide_cover`]) for two lengths of
//! the whole edge: the most the faces part to one side, and the most to
//! the other. One past the band and the other within ε is a crease, both
//! within ε a touch, both past an edge that changes sign inside (D1's mixed
//! edge), at a stretch named by the cover's own points ([`CoverPoint`]). A
//! crease's sign is a claim about distance, so a stretch where the faces come
//! short of the band, or lean the other way by no more than ε, refutes no
//! crease, wherever along the edge it lies. How folded faces may come close
//! there is another question, asked of a body at rest ([`fold`]).
//!
//! Each piece decides D1's margin `sin θ · r` over its own stretch: a crossing at the arm's bound from below over the piece,
//! a touch at the reach's bounds as a station's is, each folded with the
//! analytic faces' arms over the piece ([`ContactArms`], [`AlongFaces`]).
//! A cone's arm along a ruling is a factor of the margin, exact, so toward
//! an apex the margin closes as it does where its sine does. Beside a
//! spline wall's row a crossing's arm is no longer than the wall runs
//! there ([`WallRun`]), so toward a corner that the wall narrows to it
//! closes too, at any angle. Such a wall may bound no arm at the corner, so
//! a row's crossing falls back to the arm over each piece's own stretch
//! ([`Factor::arm`]), and its sine is read clear of the factor that vanishes
//! at the corner ([`clear_of_corners`]).
//!
//! **The crossing, the touch and a row's distance from its plane are
//! bounds over their piece** (a hull of coefficients over a
//! hull of norms), so each is decided as one ([`Margin::hull_bound`]),
//! which asks the symbolic tier for no proof. A touch or a row on its
//! plane may be an identity over a box of any width, and there the tier is
//! asked of the form itself, at a free point of it ([`Identity`]), and not
//! of its bound: once for an analytic pair's edge, once for each knot span
//! of a row. A piece whose two ends straddle the band read alone, and whose
//! sine has a class at no node, is not halved ([`unread_throughout`]):
//! what is wide there is the parameters' box, and no cut of the edge
//! narrows it.

mod change;
mod coefficients;
pub(crate) mod fold;

pub(crate) use change::{
    ChangeThere, NormalThere, at_vertex, changes_over, crossing_beside, faces_at_end, place_at,
    reach_past,
};

use std::borrow::Cow;
use std::rc::Rc;

use coefficients::Coefficients;

use geom_core::decision::Escalation;
use geom_core::k_stats::{AttemptEnd, Magnitude};
use geom_core::{Band, Decide, Held, Indeterminate, Lever, Margin, NonzeroSign, Real, Sign, Vec3};

use geom::{Curve3, Surface};

geom_core::decisions! {
    /// How two faces meet along an edge, over the whole of it.
    pub enum ContactRead {
        /// A piece crosses: the sine is off zero, at the edge's least
        /// arm.
        Crossing,
        /// A piece touches: the sine is zero, at the edge's greatest
        /// arm.
        Touch,
        /// Which side of a cone's apex plane an end of a ruling
        /// keeps.
        RulingApex,
        /// A spindle's carrier is one of its meridians.
        Meridian,
        /// A touch's readings at the reach's two bounds disagree.
        TouchStraddle,
        /// Folded faces open steadily from an end of the edge over every
        /// stretch where they come short of the band.
        Opens,
        /// The faces' outward normals agree along a stretch: the two lie
        /// flat there, and run on to opposite sides of the edge.
        LiesFlat,
        /// The edge a spline wall holds as a row lies on the plane it
        /// meets there.
        RowOnPlane,
        /// Which way an edge runs along a spline wall's row.
        RowWay,
        /// Where a breakpoint, or a change of the crease, lies on the edge,
        /// against an end of it or another curve's breakpoint; and that the
        /// edge runs past the band along a spline carrier.
        RowSpan,
        /// Whether a stretch of a knot span at an end of the edge is read,
        /// a choice ([`kept`]).
        RowSpanKept,
        /// A row, and each chart that leaves it, has a direction over a
        /// knot span: how far each runs.
        RowRegular,
        /// The crossing of a screw's wall along its strut or its rim, one
        /// sign over the whole of it.
        ScrewCrossing,
        /// Which way such an edge runs along its wall's chart.
        ScrewWay,
        /// A chart leaves its row at every point of it but the edge's ends
        /// ([`sides_along`]): how far it goes.
        RowLeaves,
        /// Which way two faces that touch along a row leave it: on across
        /// it, or folded back ([`sides_along`]).
        RowSide,
        /// Where two faces change how they meet, how far a chart leaves
        /// the edge: nowhere, where the face has no normal there.
        ChangeNormal,
        /// How far a face goes from the edge: between such a place and the
        /// edge's end beside it, or a lean's share of it over a stretch that
        /// may hide one.
        ChangePast,
        /// The edge's class does not turn on the order its curves'
        /// breakpoints fall in, where that order is not decided.
        RowOrder,
        /// The pairings of the curves' pieces at one place are few
        /// enough to read: a bound on the work, and no length in band.
        RowPairings,
    }
}

/// A touch's rows at the reach: a touch and a crossing are two actions.
const CONTACT_TOUCH_ROWS: crate::ReachRows<ContactRead, crate::EverySign> = crate::ReachRows {
    name: ContactRead::Touch,
    straddle: ContactRead::TouchStraddle,
    acts: crate::EverySign,
};

/// How many times the cover halves a piece it cannot decide: as deep as a
/// place in a cut is written ([`CoverPoint`]), so that what stops it is
/// [`READS`]. A place where the faces come close and that no halving falls
/// on takes a few pieces a round, for as many rounds as the margin beside it
/// is past the band by powers of four.
// work-bound: unsettled — as `READS`: the piece is undecided, and a body at rest stands on it (work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on)
const DEPTH: u8 = 31;

/// How many times a piece is halved where it is asked which way the faces
/// leave the edge ([`sides_along`]), whether their normals agree
/// ([`normals_agree`]), or where the crease changes ([`change`]).
// work-bound: unsettled — as `READS`: the question is left unread, and a body at rest stands on it (work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on)
const SIDE_DEPTH: u8 = 10;

/// How many times a piece between two signs is halved, once both are read:
/// how closely the turn is named ([`Contact::Mixed`]), and no verdict.
// work-bound: cap — the turn is named between the two pieces read
const TURN_DEPTH: u8 = 10;

/// How many times the piece at an end of the edge is halved where a change
/// of the crease is looked for ([`change`]): the crease has a sign beside a
/// vertex that its faces may turn from a hair away, and the end is where
/// one of them may come to a point. What is left unread there is the
/// vertex's: `2^-52` of the longest edge that the session box holds
/// ([`geom_core::tolerance::SESSION_BOX_DIAGONAL`]) is under the least ε a run admits.
// work-bound: construction — the edge is left whole there, with no turn read beside its end
const END_DEPTH: u8 = 52;

/// How many pieces a cover reads in all: a round of halving that would take
/// it past this is not begun ([`decide_cover`], which counts its first cuts;
/// the reading of which way the faces leave the edge counts halves alone,
/// [`decide_side`]). A length it leaves open
/// is undecided, so the contact is not read or the turn bound stands in for
/// it ([`contact_over`]). What the cover decides is true of the faces at any
/// count, so this should be a cap. *Not yet*, by a body at rest: its check
/// passes an edge that spent one without a word, so a body can stand that a
/// deeper reading refuses as mixed
/// (`work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md`).
// work-bound: unsettled — the contact is left unread, and a body at rest stands on it without a word (work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on)
const READS: usize = 513;

/// How many orders of a zero are divided out of a chart's normal at an end of
/// the edge ([`Sides::first`]).
// work-bound: unsettled — as `DEPTH`: an end that vanishes to a higher order is undecided, and a body at rest stands on it (work/sectarms/an-honest-flush-edge-ends-unread-where-its-wall-all-but-touches-zero)
const END_ORDERS: usize = 2;

/// How many pieces a conic's span is cut into first: a whole turn's
/// eighths, so each piece's half-angle stays within `tan(π/16)`.
// work-bound: unspendable — every piece is read, and how flat each is turns on how many
const CONIC_PIECES: u32 = 8;

/// **A point of the reader's cover of an edge**: the cover's first cut
/// `piece` (a conic span's eighth, a line's whole span, a spline
/// carrier's knot span, or on a wall's row the stretch between two
/// breakpoints of the edge's curve or of a row), at the fraction
/// `num / 2^depth` along it, in the edge's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CoverPoint {
    /// The first cut's index, in the cover's order.
    pub piece: u32,
    /// The fraction's numerator.
    pub num: u64,
    /// The fraction's power of two.
    pub depth: u8,
}

impl CoverPoint {
    /// Its place in the edge's order. The end of a first cut is not the start
    /// of the next.
    fn key(self) -> (u32, u64) {
        (
            self.piece,
            self.num << (u32::from(END_DEPTH) - u32::from(self.depth)),
        )
    }

    /// Where the halves of the piece that starts here start.
    fn halves(self) -> [Self; 2] {
        [0, 1].map(|half| Self {
            num: 2 * self.num + half,
            depth: self.depth + 1,
            ..self
        })
    }
}

impl core::fmt::Display for CoverPoint {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        let den = 1_u64 << self.depth;
        write!(f, "piece {} at {}/{}", self.piece, self.num, den)
    }
}

/// A crossing along the whole edge ([`Contact::Crossing`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Crossed<T: Real> {
    pub(crate) sign: NonzeroSign,
    /// A bound from below of the most the faces part to that side, decided
    /// past the band.
    pub(crate) parted: Held<T>,
    /// Whether some stretch of the edge is not decided past the band: how the
    /// faces lie there the crease does not say ([`fold`]). Which
    /// stretch, or whether a finer reading would leave none, is not told, so
    /// this may differ between a box and its member and is on no record.
    pub(crate) short: bool,
}

/// What the reader decided of the contact along the whole edge.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Contact<T: Real> {
    /// The faces are a crease of this sign, in the faces' chart normals and
    /// the carrier's direction: they part past the band to its side somewhere
    /// along the edge, and nowhere to the other by more than ε.
    Crossing(Crossed<T>),
    /// The faces touch along all of it.
    Touching,
    /// The crease changes sign inside the edge, between two neighbouring
    /// pieces decided past the band to opposite sides.
    Mixed {
        /// Where the stretch the reader could not split starts.
        from: CoverPoint,
        /// Where it ends.
        to: CoverPoint,
    },
    /// The faces cross along all of it, the crossing's sign changing only
    /// where two pieces of the cover abut: a knot where a spline chart's
    /// partials jump, across which the sine jumps with them rather than
    /// passing through zero. A sine continuous there
    /// could not read definitely of both signs on two closed pieces that
    /// share a point, so no touch lies between them.
    Crossings,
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
    /// The arm a crossing is decided over, from below over the edge, or
    /// over a piece of a row's own stretch ([`Factor::arm`]): the reach's,
    /// folded with a spline face's chart arm. `None` where none is read,
    /// and no crossing is decided. Read only where a piece's touch is not
    /// decided.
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
        let held = p.parallels.iter().map(crate::curvature_arm::parallel_arms);
        // A cone along a spline carrier is held by the piece itself.
        let along_spline = matches!(self.carrier, Curve3::Nurbs(_));
        let read = self.over_stretch(p.stretch(), along_spline)?;
        Some(held.fold(read, least_arms))
    }

    /// **The dihedral's sine's numerator at a point of the carrier**,
    /// `(∇F₊ × ∇F₋)·C′` of the faces' [`gradient`]s, by a positive factor:
    /// at the parameter `s` of a line, and at the half-angle
    /// `s = tan(θ/2)` of a conic. Either way it is one polynomial in `s`
    /// for the whole carrier, so where it is zero with `s` free it is zero
    /// at every point of the edge, a conic's at `θ = π` by continuity.
    /// `None` along a spline carrier, whose form is another on each knot
    /// span.
    ///
    /// Each gradient is a multiple of its face's normal that vanishes only
    /// off the face and at a chart's singular points, so along an edge at
    /// isolated points at most ([`Regular::ByConstruction`]): the numerator
    /// vanishes identically only where the faces' normals are parallel
    /// along all of it.
    fn sine_numerator(self, s: T) -> Option<T> {
        let h = match (self.carrier, self.carrier.conic()) {
            (Curve3::Nurbs(_), _) => return None,
            (_, Some(conic)) => conic_about(conic, T::zero(), &Bern::constant(s)),
            (_, None) => line_piece(self.carrier, (s, s)),
        };
        let [plus, minus] = self.faces;
        let normals = bvec_cross(&gradient(plus, &h)?, &gradient(minus, &h)?)?;
        Some(bvec_dot(&normals, &h.d)?.at(s))
    }

    /// The faces' arms over `piece`, a cone's left out where the caller
    /// holds it (`cones_held`) or it is a ruling's.
    fn over_stretch(self, piece: (T, T), cones_held: bool) -> Option<Bounds<T>> {
        let held = cones_held || matches!(self.carrier, Curve3::Line(_));
        self.faces
            .into_iter()
            .filter(|face| !(held && matches!(face, Surface::Cone(_))))
            .try_fold((None, None), |bounds: Bounds<T>, face| {
                // Only a cone's and a spheroid's arm varies along the
                // carrier; any other face's is one over every stretch,
                // the edge's.
                let stretch = match face {
                    Surface::Cone(_) | Surface::Spheroid { .. } => piece,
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

/// An arm from below over the stretch of the edge between two of the
/// carrier's parameters, the lesser first; `None` where none is read.
type ArmOver<'r, T> = &'r dyn Fn((T, T)) -> Option<Lever<Held<T>>>;

/// **An arm read once, when first asked**: a spline face's bound walks
/// its chart, which a cover that decides only touches never needs. An arm
/// already in hand is held as it is ([`LazyArm::known`]). A chart's arm is
/// a bound, so the arm is [`Held`].
#[derive(Clone, Copy)]
pub(crate) enum LazyArm<'r, T: Real> {
    /// The arm, in hand.
    Known(Lever<Held<T>>),
    /// The arm over the whole edge that `read` returns, read into `cell` on
    /// first use, and the arm `over` a stretch of it.
    Deferred {
        cell: &'r core::cell::OnceCell<Option<Lever<Held<T>>>>,
        read: &'r dyn Fn() -> Option<Lever<Held<T>>>,
        over: ArmOver<'r, T>,
    },
}

impl<'r, T: Real> LazyArm<'r, T> {
    /// The arm `read` returns over the whole edge, read into `cell` on first
    /// use, and `over` a stretch of it.
    pub(crate) fn new(
        cell: &'r core::cell::OnceCell<Option<Lever<Held<T>>>>,
        read: &'r dyn Fn() -> Option<Lever<Held<T>>>,
        over: ArmOver<'r, T>,
    ) -> Self {
        Self::Deferred { cell, read, over }
    }

    /// The arm `arm`, a reading, with nothing left to read.
    pub(crate) fn known(arm: Lever<T>) -> Self {
        Self::Known(arm.held_read())
    }

    /// The arm, read now if it has not been.
    pub(crate) fn get(self) -> Option<Lever<Held<T>>> {
        match self {
            Self::Known(arm) => Some(arm),
            Self::Deferred { cell, read, .. } => *cell.get_or_init(read),
        }
    }

    /// The arm over `stretch` alone. An arm in hand is one over any.
    fn over(self, stretch: (T, T)) -> Option<Lever<Held<T>>> {
        match self {
            Self::Known(arm) => Some(arm),
            Self::Deferred { over, .. } => over(stretch),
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
pub(crate) struct Bern<T>(Coefficients<T>);

impl<T: Real> Bern<T> {
    /// The form of the coefficients `row`.
    fn of(row: impl IntoIterator<Item = T>) -> Self {
        Self(row.into_iter().collect())
    }

    /// The constant `c`.
    pub(crate) fn constant(c: T) -> Self {
        Self::of([c])
    }

    /// The line from `a` at `x = 0` to `b` at `x = 1`.
    pub(crate) fn line(a: T, b: T) -> Self {
        Self::of([a, b])
    }

    fn degree(&self) -> usize {
        self.0.len() - 1
    }

    /// The same polynomial at degree `n`, at least its own.
    fn elevated(&self, n: usize) -> Cow<'_, Coefficients<T>> {
        let mut c = Cow::Borrowed(&self.0);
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
        Self::of(a.iter().zip(b.iter()).map(|(&x, &y)| f(x, y)))
    }

    pub(crate) fn plus(&self, o: &Self) -> Self {
        self.zip(o, |x, y| x + y)
    }

    pub(crate) fn minus(&self, o: &Self) -> Self {
        self.zip(o, |x, y| x - y)
    }

    pub(crate) fn scaled(&self, k: T) -> Self {
        Self::of(self.0.iter().map(|&c| c * k))
    }

    /// The product, of degree the sum of the two
    /// ([`geom_core::spline::derivative::row_product_terms`]). `None` past
    /// degree 56, a limit that no bound needs. What a longer product is for
    /// is a cover's crossing, whose sine is then not formed. *Not yet* read
    /// without it: a wall of degree 16 along its row on a plane is left
    /// unread, and a body at rest stands on that edge
    /// (`work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on.md`).
    pub(crate) fn times(&self, o: &Self) -> Option<Self> {
        if self.degree() + o.degree() > geom_core::spline::pieces::BINOMIAL_EXACT_MAX {
            return None;
        }
        geom_core::spline::derivative::row_product_terms(&self.0, &o.0).map(Self::of)
    }

    /// The derivative in `x`, a degree lower.
    pub(crate) fn derivative(&self) -> Self {
        let n = self.degree();
        if n == 0 {
            return Self::constant(T::zero());
        }
        let k = T::integer(n);
        Self::of(self.0.windows(2).map(|w| (w[1] - w[0]) * k))
    }

    /// The form over `x`, or over `1 − x`, which it is zero with at `end`, a
    /// degree lower: its coefficient there is not read
    /// ([`geom_core::spline::derivative::over_end`]). A constant is itself.
    fn without_zero_at(self, end: End) -> Self {
        let high = match end {
            End::Start => false,
            End::Finish => true,
        };
        let ratio = |c: T, n: usize, k: usize| c * T::integer(n) / T::integer(k);
        geom_core::spline::derivative::over_end(&self.0, high, ratio).map_or(self, Self::of)
    }

    /// The two halves at `x = 1/2`, each on its own `[0, 1]` (de Casteljau).
    /// Each step is an average, so a box's halves are no wider than it is:
    /// a step from one coefficient toward the next reads the one twice, and
    /// doubles its width at every level.
    fn halves(&self) -> (Self, Self) {
        let half = T::from_f64(0.5);
        self.split_by(|a, b| (a + b) * half)
    }

    /// The pieces over `[0, x]` and `[x, 1]`, each on its own `[0, 1]`.
    pub(crate) fn split_at(&self, x: T) -> (Self, Self) {
        self.split_by(|a, b| a + (b - a) * x)
    }

    /// De Casteljau's split, `between` the point it takes between two.
    fn split_by(&self, between: impl Fn(T, T) -> T) -> (Self, Self) {
        let n = self.0.len();
        // Each level leaves one more coefficient of the right half in place,
        // and its first is the left half's next.
        let mut right = self.0.clone();
        let mut left = right.clone();
        for level in 1..n {
            for i in 0..n - level {
                right[i] = between(right[i], right[i + 1]);
            }
            left[level] = right[0];
        }
        (Self(left), Self(right))
    }

    /// Its value at `x`.
    fn at(&self, x: T) -> T {
        self.split_at(x).1.0[0]
    }

    /// Its value at `x = i/n`, `0 < i < n`: each step is a mean of two
    /// coefficients by weights that hold neither, so over a box it is no wider
    /// than they are, as a half is ([`Self::halves`]).
    fn node(&self, i: usize, n: usize) -> T {
        let [far, near] = [i, n - i].map(|k| T::integer(k) / T::integer(n));
        self.split_by(|a, b| a * near + b * far).1.0[0]
    }

    /// The form over `[a, b]` of its `[0, 1]`, on that stretch's own
    /// `[0, 1]`: coefficient `k` is the blossom at `n − k` times `a` and `k`
    /// times `b`, so a stretch of no length is the value there.
    fn over(&self, a: T, b: T) -> Self {
        let n = self.degree();
        Self::of((0..=n).map(|k| {
            let mut row = self.0.clone();
            for level in 1..=n {
                let x = if level <= n - k { a } else { b };
                for i in 0..=n - level {
                    row[i] = row[i] + (row[i + 1] - row[i]) * x;
                }
            }
            row[0]
        }))
    }

    /// The form over `x` at [`End::Start`], over `1 − x` at [`End::Finish`],
    /// its coefficient at that end taken for zero ([`Sides::first`]).
    fn over_end(&self, end: End) -> Self {
        let n = self.degree();
        let over = |i: usize| self.0[i] * T::integer(n);
        Self(match end {
            End::Start => (0..n).map(|i| over(i + 1) / T::integer(i + 1)).collect(),
            End::Finish => (0..n).map(|i| over(i) / T::integer(n - i)).collect(),
        })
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
pub(crate) struct Piece<T: Real> {
    /// The first cut it lies in.
    origin: u32,
    /// Its place in that cut: `[num, num + 1] / 2^depth`.
    num: u64,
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
    /// Whether its sine is asked for an identity ([`Vanishing`]): a first
    /// cut's is, and a half's only while its whole's norms were not
    /// bounded off zero, where nothing is proved. A half's sine is
    /// identically zero only where its whole's is.
    asks: bool,
    /// The reading of a cut it is part of, where the edge may not hold it
    /// ([`stretches`]): it stands only as [`stands`] says.
    open: Option<Reading>,
    /// How the faces lie to each other, where the cover was asked for it.
    facing: Option<Facing<T>>,
    /// How far each spline wall runs from the edge.
    runs: Vec<WallRun<T>>,
    /// The first cut's own directions, whole however far the piece is
    /// halved; `None` between two analytic faces.
    directions: Option<Rc<Directions<T>>>,
    /// The crossing's arm over its own stretch, once read ([`Factor::arm`]).
    arm: OwnArm<T>,
}

/// A crossing's arm over one piece's stretch, read once.
type OwnArm<T> = Rc<core::cell::OnceCell<Option<Lever<Held<T>>>>>;

/// **The cosine between the faces' normals over a piece**, in the same
/// normals and the same senses as its sine: `form` over the square roots of
/// the normals' own squares.
#[derive(Clone, Debug)]
struct Facing<T> {
    form: Bern<T>,
    squares: Vec<Bern<T>>,
}

impl<T: Real> Facing<T> {
    fn halves(&self) -> [Self; 2] {
        let (a, b) = self.form.halves();
        let (left, right) = self.squares.iter().map(Bern::halves).unzip();
        [(a, left), (b, right)].map(|(form, squares)| Self { form, squares })
    }
}

/// **How far a spline wall runs from the edge over a piece**, square to it:
/// the farthest that any row of its net lies from its row on the edge, at
/// the edge's own place. The wall there is a mean of its net's rows, by
/// positive weights, so no point of it lies farther. The whole net is read
/// and not its first step off the edge, which is as short as the chart's
/// parameter is slow there, and says nothing of where the wall ends.
///
/// The faces part there by no more than the sine times it, whatever longer
/// arm the sine holds for: where a wall narrows to nothing it parts from
/// the other face by nothing, at any angle. So a crossing's length is no
/// longer than this one ([`factor_length`]). Where the wall narrows to a
/// point its normal vanishes and the sine is the quotient of two last
/// digits; the run is as small there, and so is the length.
#[derive(Clone, Debug)]
struct WallRun<T> {
    /// For each other row of the net, the square of `C′ ×` its offset from
    /// the edge's row, over the square of both their weights, and its weight.
    rows: Vec<(Bern<T>, Bern<T>)>,
    /// The edge's row's weight.
    weight: Bern<T>,
    /// `|C′|²`.
    tangent: Bern<T>,
}

impl<T: Real> WallRun<T> {
    /// This over what `part` takes of each of its forms.
    fn map(&self, part: impl Fn(&Bern<T>) -> Bern<T>) -> Self {
        Self {
            rows: self.rows.iter().map(|(a, w)| (part(a), part(w))).collect(),
            weight: part(&self.weight),
            tangent: part(&self.tangent),
        }
    }

    fn halves(&self) -> (Self, Self) {
        (self.map(|f| f.halves().0), self.map(|f| f.halves().1))
    }

    /// How far it runs, from below over the piece.
    fn least(&self) -> T {
        let most = |form: &Bern<T>| form.hull().1;
        let own = most(&self.tangent) * most(&self.weight).powi(2);
        let run = |(square, weight): &(Bern<T>, Bern<T>)| {
            let square = square.hull().0.max(T::zero());
            (square / (own * most(weight).powi(2))).sqrt()
        };
        self.rows.iter().map(run).fold(T::zero(), T::max)
    }
}

/// **The directions a spline row's first cut reads its sine between**,
/// where the way the faces meet changes is told from ([`change`]).
#[derive(Clone, Debug)]
struct Directions<T> {
    /// The first cut's sine, signed as the piece's, with any factor that
    /// vanishes at a corner still in it.
    sine: Bern<T>,
    /// The derivative along the edge the normals are formed with.
    tangent: BVec<T>,
    /// Each face's normal along the row, the plus face's first, turned to
    /// the face's own chart normal.
    normals: [Along<T>; 2],
}

/// A face's normal along a row ([`Directions`]).
#[derive(Clone, Debug)]
enum Along<T> {
    /// A spline chart's: it vanishes where the chart does not leave the row.
    Chart {
        /// The tangent `×` the numerator of `D`.
        normal: BVec<T>,
        /// The row's own weight, whose square divides the chart's **rate**
        /// across the row: `normal` over that square is the tangent `× D`.
        /// Never a distance.
        rate_weight: Bern<T>,
        /// The row's weight times the next one's
        /// ([`PosedRow::weight_products`]), which divides the **distance**
        /// from the row to the next one: `normal` over it is the tangent `×`
        /// the way between them. Never a rate.
        distance_weights: Bern<T>,
        /// The chart's derivative across the row over its whole width there,
        /// in `D`s ([`PosedRow::widths`]).
        widths: T,
    },
    /// A plane's unit normal, component by component.
    Plane([T; 3]),
}

impl<T: Real> Along<T> {
    /// A posed chart's `normal`, turned back to its face's own chart normal
    /// where the pose `flips` it, over the row's own weight and that
    /// times the next one's.
    fn chart(
        normal: &BVec<T>,
        [rate_weight, distance_weights]: [Bern<T>; 2],
        widths: T,
        flips: bool,
    ) -> Self {
        let normal = if flips {
            normal.each_ref().map(|c| c.scaled(-T::one()))
        } else {
            normal.clone()
        };
        Self::Chart {
            normal,
            rate_weight,
            distance_weights,
            widths,
        }
    }

    /// The two faces' normals where `wall` meets a plane of unit normal `n`,
    /// the plus face where `plane_plus`.
    fn beside_a_plane(wall: Self, n: Vec3<T>, plane_plus: bool) -> [Self; 2] {
        let plane = Self::Plane([n.x, n.y, n.z]);
        if plane_plus {
            [plane, wall]
        } else {
            [wall, plane]
        }
    }
}

/// **One reading of the walls across a cut that is no one place**
/// ([`stretches`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Reading {
    /// The cut, by its place among the edge's.
    cut: usize,
    /// Whether the walls' spans there are laid on each other, and not read
    /// where they lie ([`Cut::laid`]).
    laid: bool,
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
    /// Asked, and decided ([`Regular::about`]).
    Decided,
    /// Asked, and not decided: the piece reads no class.
    Undecided(Indeterminate),
}

impl Regular {
    /// Decided past the band ([`ContactRead::RowRegular`]) in metres: how far
    /// the edge runs, and how far each wall's next row lies from it square to
    /// it, `|C′ × D| / |C′|`, from the squares `run` of `C′`'s numerator, at
    /// most `under` its denominator, and `normals` of each `C′ × D`, each
    /// wall's over the product of its two rows' weights
    /// ([`PosedRow::weight_products`]). The greatest coefficient of a square
    /// stands for it: a square is identically zero only where all of them
    /// are, and a chart collapsed at one end alone keeps the others. A chart
    /// whose second net row is its first, or slides along it, leaves the edge
    /// nowhere and has no normal there.
    ///
    /// The run is how far the edge would go at the span's greatest rate
    /// over `over` of the span's lengths in the parameter, the whole
    /// edge's: a stretch has a direction however short it is, and one the
    /// curve stands still on has none. "None" is the band's answer and no
    /// accident: a rate that goes no more than the band over the whole edge
    /// is decided to be none, and one in band, as where a curve slows toward
    /// a cusp, escalates as that. Either way the piece reads no class.
    ///
    /// `bends` are the denominators of the walls' maps at the stretch's ends
    /// ([`Bend`]), which have to be positive for a wall's form to be read
    /// along the edge at all: each is measured as that part of the run.
    fn about<T: Decide>(
        (run, under, over): (&Bern<T>, T, T),
        normals: &[(&Bern<T>, &Bern<T>)],
        bends: &[T],
        band: Band,
    ) -> Self {
        use geom_core::k_stats::{Ended, Unanswered, read_in_turn};
        let top = |b: &Bern<T>| b.hull().1;
        let along = top(run);
        let far = over * along.sqrt() / under;
        // Where the curve stands still each quotient is 0/0, and the run
        // alone answers.
        let least = normals
            .iter()
            .map(|(n, w)| (top(n) / along).sqrt() / top(w))
            .fold(far, T::min);
        let least = along.select_le_zero(far, least);
        let least = bends.iter().fold(least, |least, &b| least.min(far * b));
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

/// **How far a carrier is from an axis, over a piece**: a cone's parallel
/// radius where it is the cone's axis. It is held as its square's numerator and
/// denominator, both Bernstein forms over the piece, so a piece halved
/// reads the arm of its own half.
#[derive(Clone, Debug)]
pub(crate) struct Parallel<T> {
    num: Bern<T>,
    den: Bern<T>,
}

impl<T: Real> Parallel<T> {
    /// Along `h`, about the axis through `on` along the unit `axis`.
    fn along((on, axis): (geom_core::Point3<T>, Vec3<T>), h: &Homogeneous<T>) -> Option<Self> {
        let on = Vec3::new(on.x, on.y, on.z);
        let rel = bvec_minus(&h.x, &bvec_along(on, &h.q));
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
/// in `[0, 1]` exact along the ruling, zero at the apex.
#[derive(Clone, Debug)]
struct Ruling<T> {
    scale: Bern<T>,
    arm: Lever<T>,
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
            asks: true,
            open: None,
            facing: None,
            runs: Vec::new(),
            directions: None,
            arm: OwnArm::default(),
        }
    }

    /// The carrier's parameters its stretch lies between, the lesser first.
    fn stretch(&self) -> (T, T) {
        let (a, b) = (self.param(self.num), self.param(self.num + 1));
        (a.min(b), a.max(b))
    }

    /// Its two halves, which ask for their identity where `asks` says.
    fn halves(&self, asks: bool) -> [Self; 2] {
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
                let arm = r.arm;
                (Ruling { scale: a, arm }, Ruling { scale: b, arm })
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
        let (w0, w1) = self.runs.iter().map(WallRun::halves).unzip();
        let [f0, f1] = match &self.facing {
            Some(facing) => facing.halves().map(Some),
            None => [None, None],
        };
        let half = |at: CoverPoint, sine, (up, down), rulings, parallels, (facing, runs)| Self {
            origin: at.piece,
            num: at.num,
            depth: at.depth,
            map: self.map,
            sine,
            up,
            down,
            regular: self.regular,
            rulings,
            parallels,
            asks,
            open: self.open,
            facing,
            runs,
            directions: self.directions.clone(),
            arm: OwnArm::default(),
        };
        let [first, second] = self.start().halves();
        [
            half(first, s0, (u0, d0), r0, p0, (f0, w0)),
            half(second, s1, (u1, d1), r1, p1, (f1, w1)),
        ]
    }

    /// The piece's point at `node`, as a piece that asks for no identity:
    /// each form its value there, which at an end is that form's own end
    /// coefficient. Every piece halving makes that keeps the end keeps
    /// those coefficients.
    fn point(&self, node: Node) -> Self {
        let inside = |i: usize, n: usize| T::integer(i) / T::integer(n);
        let value = |form: &Bern<T>| {
            Bern::constant(match node {
                Node::End(End::Start) => form.0[0],
                Node::End(End::Finish) => form.0[form.degree()],
                Node::Inside(i, n) => form.node(i, n),
            })
        };
        let values = |forms: &[Bern<T>]| forms.iter().map(value).collect();
        let at = match node {
            Node::End(End::Start) => self.param(self.num),
            Node::End(End::Finish) => self.param(self.num + 1),
            Node::Inside(i, n) => {
                let along = T::integer(self.num) + inside(i, n);
                self.map.at(along / T::integer(1_u64 << self.depth))
            }
        };
        Self {
            map: ParamMap::Affine(at, at),
            sine: value(&self.sine),
            up: values(&self.up),
            down: values(&self.down),
            rulings: self
                .rulings
                .iter()
                .map(|r| Ruling {
                    scale: value(&r.scale),
                    ..r.clone()
                })
                .collect(),
            parallels: self
                .parallels
                .iter()
                .map(|r| Parallel {
                    num: value(&r.num),
                    den: value(&r.den),
                })
                .collect(),
            runs: self.runs.iter().map(|r| r.map(&value)).collect(),
            asks: false,
            arm: OwnArm::default(),
            ..self.clone()
        }
    }

    /// **Whether the faces are decided to lie flat over it**: their outward
    /// normals agree, the cosine between them decided positive at `arm`.
    /// Where the faces' senses agree their outward normals stand as their
    /// chart normals do.
    fn lies_flat(&self, senses_agree: bool, arm: Lever<T>, band: Band) -> bool
    where
        T: Decide,
    {
        let Some(Facing { form, squares }) = &self.facing else {
            return false;
        };
        let (lo, hi) = form.hull();
        let least = if senses_agree { lo } else { -hi };
        let over = squares.iter().fold(T::one(), |over, b| over * b.hull().1);
        geom_core::k_stats::one_sided(
            ContactRead::LiesFlat,
            Margin::levered(least / over.sqrt(), arm).hull_bound(),
            band,
            "a proof: where the faces come short of the band the cosine is near one or minus one, so a box that does not show it holds no member that does",
        )
        .prunes(geom_core::SizedPass::Positive)
        .is_some()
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
    fn param(&self, num: u64) -> T {
        let x = T::integer(num) / T::integer(1_u64 << self.depth);
        self.map.at(x)
    }

    /// Where it ends in the edge's order: the next piece's [`Self::key`]
    /// where the two abut.
    fn end_key(&self) -> (u32, u64) {
        let (origin, end) = self.end().key();
        if end == 1_u64 << END_DEPTH {
            (origin + 1, 0)
        } else {
            (origin, end)
        }
    }

    /// Its place in the edge's order.
    fn key(&self) -> (u32, u64) {
        self.start().key()
    }
}

/// An end of the edge, in the cover's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    Start,
    Finish,
}

/// Where a piece is read at a point ([`Piece::point`]).
#[derive(Clone, Copy, Debug)]
enum Node {
    End(End),
    /// `x = i/n`, `0 < i < n`.
    Inside(usize, usize),
}

/// One piece's reading.
#[derive(Clone, Copy, Debug)]
enum PieceRead {
    /// Decided past the band over all of it, to this side.
    Crossing(NonzeroSign),
    /// Within ε over all of it, to either side.
    Touching,
    /// Neither.
    Undecided(Open),
}

/// What a piece that reads no class leaves open.
#[derive(Clone, Copy, Debug)]
struct Open {
    cause: Indeterminate,
    /// Whether its faces part by no more than ε over all of it, to the
    /// positive side and to the negative.
    within: [bool; 2],
}

impl PieceRead {
    /// The crossing's sign.
    fn crossing(self) -> Option<NonzeroSign> {
        match self {
            Self::Crossing(sign) => Some(sign),
            Self::Touching | Self::Undecided(_) => None,
        }
    }

    /// Whether the faces part to `side` by no more than ε over all of it.
    fn within(self, side: NonzeroSign) -> bool {
        match self {
            Self::Crossing(sign) => sign != side,
            Self::Touching => true,
            Self::Undecided(Open {
                within: [positive, negative],
                ..
            }) => match side {
                NonzeroSign::Positive => positive,
                NonzeroSign::Negative => negative,
            },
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
    /// The least of [`WallRun::least`] over its walls; `None` where none is
    /// a spline's.
    run: Option<T>,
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
/// The escalation [`Regular::about`] left.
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
        run: p.runs.iter().map(WallRun::least).reduce(T::min),
    })
}

/// The most a form is in magnitude over a piece whose norms are `norms`
/// ([`Norms::magnitude`]).
fn most_of<T: Decide>(form: &Bern<T>, norms: Norms<T>) -> T {
    let (lo, hi) = form.hull();
    norms.magnitude(lo.abs().max(hi.abs()))
}

/// **The arm a factor's crossing is decided over**: the caller's arm
/// folded with the faces' over the piece, or none where a face's is not
/// read; on a spline chart's row the caller's over the edge, or over the
/// piece's own stretch.
#[derive(Clone, Debug)]
enum CrossingArm<'r, T: Real> {
    Unread,
    Folded(LazyArm<'r, T>, Option<Lever<T>>),
    Row {
        arm: LazyArm<'r, T>,
        stretch: (T, T),
        own: OwnArm<T>,
    },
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
    /// The identity its touch asks for past its bound, where the piece asks
    /// for one.
    vanishing: Option<Vanishing<'r, T>>,
}

/// **What a factor's form may vanish identically by**: along a line or a
/// conic between two analytic faces the edge's own sine
/// ([`AlongFaces::sine_numerator`]), one question for all of its cuts;
/// on any other cover `form`, the piece's own, which says nothing of the
/// next knot span's.
#[derive(Clone, Debug)]
struct Vanishing<'r, T: Real> {
    faces: Option<AlongFaces<'r, T>>,
    form: Bern<T>,
}

impl<T: Decide> Vanishing<'_, T> {
    /// Its [`Identity`].
    fn at(&self, free: &dyn Fn(T) -> T) -> T {
        self.faces
            .and_then(|faces| faces.sine_numerator(free(T::from_f64(0.5))))
            .unwrap_or_else(|| form_identity(&self.form, free))
    }
}

impl<'r, T: Real> Factor<'r, T> {
    /// **The arm a lean against the crease is measured across**
    /// ([`keeps_within`]): the arm a touch is, so a lean within ε is one the
    /// band reads as no lean. The one place it is chosen.
    fn lean_arm(&self) -> crate::ReachBounds<'r, T> {
        self.touching
    }

    /// **The arm a crossing of sine `x` is levered at.** On a spline chart's
    /// row the chart's arm over the whole edge, one read for every piece,
    /// where that decides `x` off zero; else its arm over the piece's own
    /// stretch, where that does. A chart may bound no arm at one point of an
    /// edge, as at an apex, where the bend has no bound, and then the edge
    /// has none, though each piece clear of the point has its own.
    ///
    /// Either is a bound from below at every point of the piece, so each
    /// levers a length the faces part by there, and which of the two decided
    /// is on no record, as which cut did is not. A piece that reaches the
    /// apex still reads no crossing: what the crease asks of it is its lean,
    /// at the reach ([`Self::lean_arm`]).
    ///
    /// No arm is longer than the reach, and no crossing than `run`, how far
    /// the faces part where the wall ends ([`factor_length`]): so where either
    /// is not decided past the band the piece's own arm is not read, and a
    /// piece beside the corner seldom reads one.
    fn arm(&self, x: Held<T>, run: Option<Held<T>>, band: Band) -> Option<Lever<Held<T>>>
    where
        T: Decide,
    {
        let (arm, stretch, own) = match &self.crossing {
            CrossingArm::Unread => return None,
            CrossingArm::Folded(arm, fold) => {
                let arm = arm.get()?;
                return Some(fold.map_or(arm, |f| arm.min(f.held_read())));
            }
            CrossingArm::Row { arm, stretch, own } => (arm, stretch, own),
        };
        let edge = arm.get();
        let crossed = |length: Held<T>| aside(|| matches!(crosses(length, band), Ok(true)));
        let past = |arm: Lever<Held<T>>| crossed(x * arm.length());
        let reach = self.touching.below().held_read();
        if edge.is_some_and(past) || !past(reach) || run.is_some_and(|run| !crossed(run)) {
            return edge;
        }
        let own = *own.get_or_init(|| arm.over(*stretch));
        own.filter(|&own| past(own)).or(edge).or(own)
    }
}

/// **A piece's factors** ([`Factor`]): its sine at the caller's arms
/// folded with its analytic faces' over its own stretch, then one per
/// ruling it lies on.
fn factors<'r, T: Decide>(
    p: &Piece<T>,
    arms: ContactArms<'r, T>,
    faces: Option<AlongFaces<'r, T>>,
) -> Vec<Factor<'r, T>> {
    // Where the sine vanishes identically, so does each ruling's product
    // with it.
    let vanishing = vanishing(p, faces);
    let rulings = p.rulings.iter().map(|r| match p.sine.times(&r.scale) {
        Some(form) => Factor {
            form,
            crossing: CrossingArm::Folded(LazyArm::known(r.arm), None),
            touching: crate::ReachBounds::exact(r.arm),
            vanishing: vanishing.clone(),
        },
        // Past the product's degree limit the sine stands at the arm's
        // bound from above, which decides no crossing.
        None => Factor {
            form: p.sine.clone(),
            crossing: CrossingArm::Unread,
            touching: crate::ReachBounds::exact(r.arm),
            vanishing: vanishing.clone(),
        },
    });
    core::iter::once(sine_factor(p, arms, faces))
        .chain(rulings)
        .collect()
}

/// Whether and how the piece's sine is asked to vanish ([`Vanishing`]).
fn vanishing<'r, T: Real>(
    p: &Piece<T>,
    faces: Option<AlongFaces<'r, T>>,
) -> Option<Vanishing<'r, T>> {
    p.asks.then(|| Vanishing {
        faces,
        form: p.sine.clone(),
    })
}

/// The piece's sine, at the edge's arms: the factor every piece has.
fn sine_factor<'r, T: Decide>(
    p: &Piece<T>,
    arms: ContactArms<'r, T>,
    faces: Option<AlongFaces<'r, T>>,
) -> Factor<'r, T> {
    let (crossing, touching) = match faces.map(|faces| faces.over(p)) {
        None => (
            // A cut that is no one place has no stretch of its own.
            match p.open {
                None => CrossingArm::Row {
                    arm: arms.crossing,
                    stretch: p.stretch(),
                    own: Rc::clone(&p.arm),
                },
                Some(_) => CrossingArm::Folded(arms.crossing, None),
            },
            arms.touching,
        ),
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
        vanishing: vanishing(p, faces),
    }
}

/// **What a bound over a stretch bounds, at a free point of it**: handed
/// the free variable's mint ([`Decide::free_identity`]), the form's value
/// there. A form that is zero there with the point free is zero at every
/// point it is a form over, for every member of the box, and so is any
/// bound of its magnitude.
type Identity<'f, T> = &'f dyn Fn(&dyn Fn(T) -> T) -> T;

/// `form` at a free point of its stretch ([`Identity`]).
fn form_identity<T: Real>(form: &Bern<T>, free: &dyn Fn(T) -> T) -> T {
    form.at(free(T::from_f64(0.5)))
}

/// **A bound decided as one, and its form's identity asked where that
/// does not decide**: `bound`'s own reading, then `margin` carrying
/// `identity`, where it proves a Zero.
///
/// `margin` is what the bound's reading decides, lever and all: an
/// identity speaks for the margin it is minted on and for nothing computed
/// from that ([`Decide::free_identity`]). Where its number is invalid
/// nothing is proved, and that is the case of a norm not bounded off zero:
/// a form that is zero beside a normal that may be is no touch.
///
/// **A definite answer off zero says only that the bound is past the
/// band**, and no caller takes more from it: each asks for a Zero, and
/// goes on past any other answer as past one not decided. A caller that
/// acts on the magnitude itself being off zero wants a bound from below.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, superseded: the bound's escalation decides nothing once its form's identity answers, and stands alone where that does not"
)]
fn bound_or_identity<T: Decide>(
    name: ContactRead,
    bound: impl FnOnce() -> Result<Magnitude, Indeterminate>,
    identity: Option<Identity<'_, T>>,
    margin: impl FnOnce() -> Option<T>,
    band: Band,
) -> Result<Magnitude, Indeterminate> {
    use geom_core::k_stats::sealed;
    let read = sealed(bound);
    if let (Err(_), Some(identity)) = (read.look(), identity) {
        let proven = sealed(|| {
            let margin = Margin::of(margin()?.free_identity(identity));
            Some(crate::dihedral::decide_magnitude(name, margin, band))
        });
        if matches!(proven.look(), Some(Ok(Magnitude::Zero))) {
            let (_proven, _undecided) = (proven.splice(), read.dropped_under("F84"));
            return Ok(Magnitude::Zero);
        }
        let _unproven = proven.dropped_under("F84");
    }
    read.splice()
}

/// **A sine's magnitude decided within the band at the touch's reach**:
/// at its bound from below, and a Zero there again at its bound from above
/// ([`crate::decide_at_reach`]), as a station's touch is; or its form's
/// `identity`, levered at the bound from above. The arm is a real length at
/// every member of the box, so the levered magnitude is zero where the form
/// is, and there at every reach.
///
/// **It is one question, and its record is the answer alone**
/// ([`geom_core::k_stats::asked_bare`]). A member decides by the bound where
/// a box over it needs the identity, so which of the two answered, and what
/// bounded the reach from above, say nothing of the touch.
///
/// Where neither answers, the bound's own refusal comes back, and the record
/// holds its margin and its finality under the question's name. The two names
/// differ where the reach's bounds disagree: the caller's
/// ([`ContactRead::TouchStraddle`]) says which reading stopped, and the
/// record's which question is open.
///
/// A bound past the band asks no identity: a form that is zero has zero in
/// every bound of it, so none that is wholly past the band is of one.
pub(crate) fn touch<T: Decide>(
    magnitude: T,
    identity: Option<Identity<'_, T>>,
    touching: crate::ReachBounds<'_, T>,
    band: Band,
) -> Result<Magnitude, Indeterminate> {
    let bound = || {
        let reading = crate::Levered::first_hull_bound(magnitude);
        let decided = crate::decide_at_reach(CONTACT_TOUCH_ROWS, reading, touching, band)
            .map_err(Escalation::erased)?;
        Ok(magnitude_said(decided.sign))
    };
    // Only a Zero of the identity is taken there, and it is one at every shorter
    // reach ([`bound_or_identity`]).
    let margin = || Some(Margin::levered(magnitude, touching.above(band)?).value());
    let within = geom_core::k_stats::asked_bare(ContactRead::Touch, || {
        bound_or_identity(ContactRead::Touch, bound, identity, margin, band).map(said_of)
    })?;
    Ok(magnitude_said(within))
}

/// What the record says of a magnitude: Zero within the band, Positive past
/// it. [`magnitude_said`] reads it back.
fn said_of(read: Magnitude) -> Sign {
    match read {
        Magnitude::Zero => Sign::Zero,
        Magnitude::Positive => Sign::Positive,
    }
}

/// The magnitude a sign says ([`said_of`]): off zero to either side is past
/// the band.
fn magnitude_said(sign: Sign) -> Magnitude {
    match sign {
        Sign::Zero => Magnitude::Zero,
        Sign::Positive | Sign::Negative => Magnitude::Positive,
    }
}

/// A factor's touch ([`touch`]): its form's bound, or its identity
/// ([`Factor::vanishing`]).
fn factor_touch<T: Decide>(
    f: &Factor<'_, T>,
    norms: Norms<T>,
    band: Band,
) -> Result<Magnitude, Indeterminate> {
    let identity = f
        .vanishing
        .as_ref()
        .map(|v| |free: &dyn Fn(T) -> T| v.at(free));
    touch(
        most_of(&f.form, norms),
        identity.as_ref().map(|i| i as Identity<'_, T>),
        f.touching,
        band,
    )
}

/// How far a factor parts the faces with `sign`: its bound off zero levered
/// at its crossing arm, and at how far a spline wall runs where that is less
/// ([`WallRun`]). A bound over the piece, which every door that decides it
/// marks as one ([`Margin::hull_bound`]).
///
/// **Only a crossing takes the shorter length.** It is a bound from below,
/// which a shorter arm keeps one. A lean is conceded on a bound from above
/// ([`Factor::lean_arm`]), at the reach: a shorter arm there would concede
/// a lean that is past the band.
///
/// # Errors
///
/// The arm unread, as the escalation it is.
fn factor_length<T: Decide>(
    f: &Factor<'_, T>,
    sign: NonzeroSign,
    norms: Norms<T>,
    band: Band,
) -> Result<Held<T>, Indeterminate> {
    let sine = toward(&f.form, sign).hull().0 * norms.least;
    let run = norms.run.map(|run| Held::read(sine * run));
    let arm = f
        .arm(Held::read(sine), run, band)
        .ok_or_else(|| crate::dihedral_side::unread(ContactRead::Crossing, band))?;
    let levered = Held::read(sine) * arm.length();
    Ok(run.map_or(levered, |run| geom_core::Arithmetic::min(levered, run)))
}

/// Whether a factor is decided off zero with `sign` at its crossing arm:
/// `false` where that is decided against, which is an answer and leaves no
/// escalation. At an arm that is a bound it is never decided against. The
/// sine is an end of its hull over the piece: at zero the factor's own arm
/// may be longer, and below zero, where a longer arm only takes the length
/// further down, another member of the hull may still stand off with `sign`.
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
    crosses(factor_length(f, sign, norms, band)?, band)
}

/// Whether a crossing's length ([`factor_length`]) is decided off zero.
pub(crate) fn crosses<T: Decide>(length: Held<T>, band: Band) -> Result<bool, Indeterminate> {
    geom_core::k_stats::decide_passing(
        ContactRead::Crossing,
        Margin::held(length).hull_bound().lower_bound(),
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
/// ([`most_parted`]), outside the door: the same question, answered.
///
/// # Errors
///
/// The question's one escalation, which the door has recorded. It quotes
/// the first sign left open, whichever that is: a sign decided against
/// ends its attempt with nothing to quote. Only where both are decided
/// against (the sine turns within the piece, at an arm that is read) does it
/// quote a rejection, the positive one.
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
                        let length = factor_length(f, NonzeroSign::Positive, norms, band)?;
                        crate::dihedral::decide_positive(
                            ContactRead::Crossing,
                            Margin::held(length).hull_bound().lower_bound(),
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
/// every touch was decided, and with the sides it keeps within ε of
/// ([`keeps_within`], one factor being enough, since the margin is the least
/// of them). A bound that decides no touch leaves the sine
/// asked whether it is an identity, where the piece asks
/// ([`Piece::asks`]).
///
/// A sine that vanishes identically is a touch only where both faces have
/// normals along the piece and the carrier a tangent. That is read first
/// ([`norm_bounds`], [`Regular`]), and the piece's own norms are in the
/// bound that carries the identity ([`bound_or_identity`]).
fn classify<T: Decide>(
    p: &Piece<T>,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> PieceRead {
    let norms = match norm_bounds(p) {
        Ok(norms) => norms,
        Err(cause) => {
            return PieceRead::Undecided(Open {
                cause,
                within: [false; 2],
            });
        }
    };
    let factors = factors(p, arms, faces);
    // A touch decided at the reach rules out a crossing at the crossing's
    // arm, which is no longer than the reach's bound from below: so the
    // touch is asked first, and the crossing's arm read only past it.
    let mut cause = None;
    for f in &factors {
        match factor_touch(f, norms, band) {
            Ok(Magnitude::Zero) => return PieceRead::Touching,
            Ok(Magnitude::Positive) => {}
            Err(escalation) => {
                cause.get_or_insert(escalation);
            }
        }
    }
    match crossing_sign(&factors, norms, band) {
        Ok(sign) => PieceRead::Crossing(sign),
        Err(crossing) => PieceRead::Undecided(Open {
            cause: cause.unwrap_or(crossing),
            within: [NonzeroSign::Positive, NonzeroSign::Negative]
                .map(|side| aside(|| factors.iter().any(|f| keeps_within(f, side, norms, band)))),
        }),
    }
}

/// `form` toward `side`: positive where the faces part to it.
fn toward<T: Real>(form: &Bern<T>, side: NonzeroSign) -> Bern<T> {
    match side {
        NonzeroSign::Positive => form.clone(),
        NonzeroSign::Negative => form.scaled(-T::one()),
    }
}

/// **Whether `f` parts to `side` by no more than ε over its piece** (C7):
/// the most its form reaches that way, a bound over the piece, decided
/// within the band at the arm a lean is measured across
/// ([`Factor::lean_arm`]).
fn keeps_within<T: Decide>(
    f: &Factor<'_, T>,
    side: NonzeroSign,
    norms: Norms<T>,
    band: Band,
) -> bool {
    let most = toward(&f.form, side).hull().1.max(T::zero());
    is_zero(touch(norms.magnitude(most), None, f.lean_arm(), band))
}

fn is_zero(read: Result<Magnitude, Indeterminate>) -> bool {
    matches!(read, Ok(Magnitude::Zero))
}

/// **A first cut with each coefficient beside its two ends that is zero by
/// construction written as zero**, or `None` where there is none. Over a box
/// the coefficient's number may enclose either side of the band however the
/// piece is cut, and its halves would each carry that width inward; the
/// expression is zero for every member ([`Identity`]). Read inward from
/// each end over the first two orders, as far as the coefficients are zero.
fn with_zeros<T: Decide>(
    p: &Piece<T>,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> Option<Piece<T>> {
    let norms = norm_bounds(p).ok()?;
    let f = sine_factor(p, arms, faces);
    let mut zeroed = p.clone();
    let mut any = false;
    let n = p.sine.degree();
    for inward in [[0, 1], [n, n.saturating_sub(1)]] {
        for k in inward.into_iter().take(n + 1) {
            let own = Bern::constant(p.sine.0[k]);
            let magnitude = norms.magnitude(own.0[0].abs());
            match touch(magnitude, None, f.lean_arm(), band) {
                Ok(Magnitude::Zero) => continue,
                Ok(Magnitude::Positive) => break,
                // discard: not-a-search — the number's bound, and the expression's identity is asked of the same coefficient below
                Err(_) => {}
            }
            let identity = |free: &dyn Fn(T) -> T| form_identity(&own, free);
            if !is_zero(touch(magnitude, Some(&identity), f.lean_arm(), band)) {
                break;
            }
            zeroed.sine.0[k] = T::zero();
            any = true;
        }
    }
    any.then_some(zeroed)
}

/// `work`'s value, its decisions dropped: a piece explored, or a factor
/// found, whose own decision is taken again where the verdict records it
/// (ledger row F86).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: each piece is explored aside (ledger row F86); the verdict's own decisions are taken again in the caller's frame (`record_undecided`, `most_parted`), a touch's deciding factor found aside first, and a lean conceded stands on no record (`decide_cover`)"
)]
pub(crate) fn aside<R>(work: impl FnOnce() -> R) -> R {
    geom_core::k_stats::sealed(work).dropped_under("F86")
}

/// **Whether halving a piece could settle neither of `sides`**, for what
/// the box is wide by: toward each, the faces' parting at both of the
/// piece's ends, read alone, encloses the band's edge, so it is within ε
/// there for no cut; and at no node of the sine (`i/n`, `n` its degree,
/// whose values are the whole polynomial) is it decided past the band.
///
/// A piece halving makes that keeps an end keeps its coefficients, and its
/// norms and arms are bounded over the end too, so its bounds hold that
/// enclosure. The nodes are where a parting past the band is looked for: one
/// between two nodes that misses every one is not found, and the edge is
/// undecided where it might have been read; a narrower box reads it (E6).
///
/// It stops on nothing but a point the box leaves open, so it never turns
/// on where the edge was cut: a point scalar's end is inside the band or
/// decided, never this. An end between the reach's two bounds
/// ([`ContactRead::TouchStraddle`]) is halved on, as those are the edge's
/// and not the box's.
fn unread_throughout<T: Decide>(
    p: &Piece<T>,
    sides: &[NonzeroSign],
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> bool {
    let straddles = |cause: &Indeterminate| {
        cause.predicate == ContactRead::Touch.erased()
            && cause.margin.kind() == geom_core::MarginKind::Enclosure
            && !geom_core::ladder::in_band(cause)
    };
    // At `node`, toward `side`: whether the parting encloses the band's edge,
    // and whether it is decided past it. `None` where no norm is read.
    let at = |node: Node, side: NonzeroSign| -> Option<(bool, bool)> {
        let point = p.point(node);
        let norms = norm_bounds(&point).ok()?;
        let factors = factors(&point, arms, faces);
        let past = factors
            .iter()
            .all(|f| matches!(factor_crosses(f, side, norms, band), Ok(true)));
        let mut wide = false;
        for f in &factors {
            let parting = toward(&f.form, side).0[0].max(T::zero());
            match touch(norms.magnitude(parting), None, f.lean_arm(), band) {
                Ok(Magnitude::Zero) => return Some((false, past)),
                Ok(Magnitude::Positive) => {}
                Err(cause) => wide |= straddles(&cause),
            }
        }
        Some((wide && !past, past))
    };
    let n = p.sine.degree();
    aside(|| {
        sides.iter().all(|&side| {
            [End::Start, End::Finish]
                .into_iter()
                .all(|end| at(Node::End(end), side).is_some_and(|(wide, _)| wide))
                && (1..n).all(|i| at(Node::Inside(i, n), side).is_some_and(|(_, past)| !past))
        })
    })
}

/// How far `p`'s faces part toward `side` at the least over it: the least of
/// its factors' ([`factor_length`]).
fn parting<T: Decide>(
    p: &Piece<T>,
    side: NonzeroSign,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> Option<Held<T>> {
    let norms = norm_bounds(p).ok()?;
    factors(p, arms, faces)
        .iter()
        .map(|f| factor_length(f, side, norms, band).ok())
        .reduce(|a, b| Some(geom_core::Arithmetic::min(a?, b?)))
        .flatten()
}

/// **The most the faces part toward `side` over the edge, as one
/// decision**: the greatest of what each piece decided past the band parts
/// by, recorded in the caller's frame. The greatest is of the expressions
/// ([`Real::max`]) and never of one piece picked by its value: pieces a
/// symmetric edge ties are told apart by rounding alone, so a pick names
/// another piece at other parameters. Where that is not decided, though a
/// piece is, the first such piece's own stands. `None` where no piece is
/// past the band toward `side`.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: the one decision of every piece is taken aside, and spliced whole where it is decided; else its recording is dropped (ledger row F86) and the first piece's own decision stands"
)]
fn most_parted<T: Decide>(
    read: &[(Piece<T>, PieceRead)],
    side: NonzeroSign,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> Option<Held<T>> {
    let lengths: Vec<Held<T>> = read
        .iter()
        .filter(|(p, got)| p.open.is_none() && got.crossing() == Some(side))
        .filter_map(|(p, _)| parting(p, side, arms, faces, band))
        .collect();
    let first = *lengths.first()?;
    let most = lengths
        .into_iter()
        .reduce(geom_core::Arithmetic::max)
        .unwrap_or(first);
    let decided = geom_core::k_stats::sealed(|| crosses(most, band));
    if matches!(decided.look(), Ok(true)) {
        let _recorded = decided.splice();
        return Some(most);
    }
    let _undecided = decided.dropped_under("F86");
    let _recorded = crosses(first, band);
    Some(first)
}

/// **The touch of every one of `pieces` as one decision**: their sines'
/// greatest magnitude, an expression as [`most_parted`]'s is, at the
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
        Some((most_of(&sine.form, norms), sine.touching))
    };
    let greatest = pieces.iter().map(sine).reduce(|a, b| {
        let ((x, a), (y, b)) = (a?, b?);
        Some((x.max(y), a.greatest(b)))
    });
    greatest.flatten().is_some_and(|(magnitude, reach)| {
        matches!(touch(magnitude, None, reach, band), Ok(Magnitude::Zero))
    })
}

/// **Whether piece `k` of `read` passes `test`**, or, of a cut that is no one
/// place ([`Piece::open`]), whether the cut does: one of its readings
/// ([`Reading`]) has every piece of it pass. Each reading is the walls within
/// the band of how they lie, so one is enough.
fn stands<P>(
    read: &[P],
    k: usize,
    open: impl Fn(&P) -> Option<Reading>,
    test: impl Fn(&P) -> bool,
) -> bool {
    let Some(Reading { cut, .. }) = open(&read[k]) else {
        return test(&read[k]);
    };
    [false, true].into_iter().any(|laid| {
        let mut of = read
            .iter()
            .filter(|&p| open(p) == Some(Reading { cut, laid }))
            .peekable();
        of.peek().is_some() && of.all(&test)
    })
}

/// Records, in the caller's frame, the reading of a piece left undecided,
/// already taken aside: each touch left undecided, then the crossing's one
/// escalation, which is the only one where every touch was decided. Hands
/// back its cause, so that it is one the log holds: the first of that
/// reading's, or the one its cut left where no direction is decided
/// ([`Regular`]), which is on the frame from where the cut was made and is
/// not asked again.
fn record_undecided<T: Decide>(
    p: &Piece<T>,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> Indeterminate {
    match classify(p, arms, faces, band) {
        PieceRead::Undecided(Open { cause, .. }) => cause,
        decided => unreachable!("one piece read twice, undecided and then {decided:?}"),
    }
}

/// **Pieces read in rounds**: `read` says what a piece reads and whether it is to
/// be halved. A round halves every such piece or, where that would read more
/// than `allowed` halves in all, only those that `goes_on` holds of, so which end
/// of the edge is read first decides nothing. Every piece read comes back with
/// what it read, in the edge's order (`from`, where it starts).
fn in_rounds<P, R>(
    first: Vec<P>,
    allowed: usize,
    mut read: impl FnMut(&P) -> (R, bool),
    goes_on: impl Fn(&P) -> bool,
    halves: impl Fn(&P, &R) -> [P; 2],
    from: impl Fn(&P) -> CoverPoint,
) -> Vec<(P, R)> {
    let mut done = Vec::new();
    let (mut round, mut halved) = (first, 0);
    while !round.is_empty() {
        let mut open = Vec::new();
        for piece in round {
            let (got, again) = read(&piece);
            if again { &mut open } else { &mut done }.push((piece, got));
        }
        if halved + 2 * open.len() > allowed {
            let (on, left): (Vec<_>, Vec<_>) =
                open.into_iter().partition(|(piece, _)| goes_on(piece));
            open = on;
            done.extend(left);
        }
        halved += 2 * open.len();
        round = open
            .iter()
            .flat_map(|(piece, got)| halves(piece, got))
            .collect();
    }
    done.sort_by_key(|(piece, _)| from(piece).key());
    done
}

/// **The contact over a cover** (module docs), from two lengths of the
/// whole edge (C7): the most its faces part to one side, and the most to
/// the other. A length is **past the band** where some piece is decided
/// past it to that side, and **within ε** where every piece is
/// ([`PieceRead::within`]). One past and the other within is a crease, both
/// within a touch, both past a change of sign ([`Contact::Mixed`],
/// [`Contact::Crossings`]); anything else is undecided. Neither turns on
/// where a piece lies along the edge, nor on where the edge was cut.
///
/// Every first cut is read, each piece at the arms over its own stretch
/// (`faces`, where the cover lies between analytic faces). Then, in whole
/// rounds, each piece is halved that could still settle a length left open
/// ([`unread_throughout`]), up to [`DEPTH`] times and until a round would
/// take the reads past [`READS`]. A member of a box bounds every piece at
/// least as tightly as the box does, so on the same first cut it halves
/// some of the pieces that the box does, and reads what the box decided.
/// Where the sign changes, the pieces between are halved on, to
/// [`TURN_DEPTH`], so that the turn is named closely.
///
/// **A pairing that the edge may not hold** ([`Piece::open`]) counts toward
/// what is within ε, since the edge may hold it: of a cut's two readings one
/// has to be, whole ([`stands`]). It puts no length past the band, since the
/// edge may not hold it. Where one alone leaves a length open the cause named
/// is the open order ([`ContactRead::RowOrder`]), and
/// never the piece's own: which pairing comes first is the order the walls
/// were handed in, which the edge does not know.
///
/// Pieces are explored with their decisions detached; the verdict's own are
/// then recorded: the most the faces part to each side that is past the band
/// ([`most_parted`]), every touch's as one ([`all_touch`]), or the whole
/// reading of the first piece left open.
///
/// **A lean conceded is on no record.** It is a bound that holds of every
/// member of a box, and a member with none would record nothing for it, so a
/// box and its member record alike. So does the parting: one decision,
/// however the cover was cut.
///
/// No comparison of two margins' values picks a piece, but one choice of
/// what to record rests on what is decided at this run's parameters: whether
/// the one decision of all the pieces is reached, or the first piece's is
/// recorded in its place. So a crossing's record is one expression at every
/// parameter where that comes out alike, and two builds it comes out
/// differently for record different margins. A touch's is its answer alone
/// ([`touch`]), whichever piece and factor decide it.
///
/// # Errors
///
/// The escalation of the first piece that leaves a length open, as
/// [`record_undecided`] hands it back.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: the one decision of every touch is taken aside, and spliced whole where it is decided; else its recording is dropped (ledger row F86) and the first piece's own decision stands"
)]
pub(crate) fn decide_cover<T: Decide>(
    first: Vec<Piece<T>>,
    arms: ContactArms<'_, T>,
    faces: Option<AlongFaces<'_, T>>,
    band: Band,
) -> Result<Contact<T>, Indeterminate> {
    let classified = |piece: Piece<T>| {
        let got = aside(|| classify(&piece, arms, faces, band));
        (piece, got)
    };
    let mut read: Vec<(Piece<T>, PieceRead)> = first
        .into_iter()
        .map(|piece| {
            let read = classified(piece);
            match read.1 {
                PieceRead::Undecided(_) => {
                    aside(|| with_zeros(&read.0, arms, faces, band)).map_or(read, classified)
                }
                _ => read,
            }
        })
        .collect();
    read.sort_by_key(|(p, _)| p.key());
    let mut spent = read.len();
    let sides = [NonzeroSign::Positive, NonzeroSign::Negative];
    let past = |read: &[(Piece<T>, PieceRead)]| {
        sides.map(|side| {
            read.iter()
                .any(|(p, got)| p.open.is_none() && got.crossing() == Some(side))
        })
    };
    loop {
        // The sides whose length `got` still leaves open.
        let past = past(&read);
        let leaves = |got: PieceRead| -> Vec<NonzeroSign> {
            let open = match past {
                [true, false] => vec![NonzeroSign::Negative],
                [false, true] => vec![NonzeroSign::Positive],
                _ => sides.to_vec(),
            };
            open.into_iter().filter(|&side| !got.within(side)).collect()
        };
        let deepest = if past == [true; 2] { TURN_DEPTH } else { DEPTH };
        // What the pieces to halve are undecided for. Halving finds no
        // direction where the cut has none. An invalid number is a norm not
        // bounded off zero, which a half's may be: nothing was proved over
        // it yet.
        let halved: Vec<Option<Indeterminate>> = read
            .iter()
            .map(|(piece, got)| match *got {
                PieceRead::Undecided(Open { cause, .. })
                    if piece.depth < deepest && norm_bounds(piece).is_ok() =>
                {
                    let sides = leaves(*got);
                    // Within ε to each side by another of its factors is no
                    // touch by any one yet.
                    let settled = sides.is_empty() && past.contains(&true);
                    let adds = cause.margin.is_invalid()
                        || !unread_throughout(piece, &sides, arms, faces, band)
                        || sides.is_empty();
                    (!settled && adds).then_some(cause)
                }
                _ => None,
            })
            .collect();
        let round = halved.iter().flatten().count();
        if round == 0 || spent + 2 * round > READS {
            break;
        }
        spent += 2 * round;
        let mut finer = Vec::with_capacity(read.len() + round);
        for (k, halved) in read.into_iter().zip(halved) {
            match halved {
                Some(cause) => {
                    let asks = k.0.asks && cause.margin.is_invalid();
                    finer.extend(k.0.halves(asks).map(classified));
                }
                None => finer.push(k),
            }
        }
        read = finer;
    }
    // Whether every piece passes `test`, a cut that is no one place by one of
    // its readings.
    let passes = |k: usize, test: &dyn Fn(PieceRead) -> bool| {
        stands(&read, k, |(p, _)| p.open, |(_, got)| test(*got))
    };
    let all = |test: &dyn Fn(PieceRead) -> bool| (0..read.len()).all(|k| passes(k, test));
    // The cause of the first piece that fails it.
    let undecided = |test: &dyn Fn(PieceRead) -> bool| -> Indeterminate {
        let failing = (0..read.len()).filter(|&k| !passes(k, test));
        let (open, held): (Vec<_>, Vec<_>) = failing.partition(|&k| read[k].0.open.is_some());
        match held.first() {
            Some(&k) => record_undecided(&read[k].0, arms, faces, band),
            None if open.is_empty() => crate::dihedral_side::unread(ContactRead::Touch, band),
            None => crate::dihedral_side::unread(ContactRead::RowOrder, band),
        }
    };
    let most = |side| most_parted(&read, side, arms, faces, band);
    let side = match past(&read) {
        [true, true] => {
            let crossed: Vec<(usize, NonzeroSign)> = (0..)
                .zip(&read)
                .filter(|(_, (p, _))| p.open.is_none())
                .filter_map(|(k, (_, got))| Some((k, got.crossing()?)))
                .collect();
            let turns = |w: &&[(usize, NonzeroSign)]| w[0].1 != w[1].1;
            let abut =
                |w: &[(usize, NonzeroSign)]| read[w[0].0].0.end_key() == read[w[1].0].0.key();
            // Crossings of opposite sign on two pieces that abut meet at a
            // jump of the sine (`Contact::Crossings`), never at a touch.
            let turn = crossed.windows(2).filter(turns).find(|w| !abut(w));
            let jump = crossed.windows(2).find(turns);
            let mixed = |w: &[(usize, NonzeroSign)]| {
                let (a, b) = (&read[w[0].0].0, &read[w[1].0].0);
                Contact::Mixed {
                    from: a.end(),
                    to: b.start(),
                }
            };
            let crosses = |got: PieceRead| got.crossing().is_some();
            let contact = match (turn, jump) {
                (Some(w), _) => mixed(w),
                (None, Some(_)) if all(&crosses) => Contact::Crossings,
                (None, Some(w)) => mixed(w),
                (None, None) => unreachable!("pieces past the band to both sides"),
            };
            for side in sides {
                let _recorded = most(side);
            }
            return Ok(contact);
        }
        [true, false] => Some(NonzeroSign::Positive),
        [false, true] => Some(NonzeroSign::Negative),
        [false, false] => None,
    };
    let Some(sign) = side else {
        let touches = |got: PieceRead| matches!(got, PieceRead::Touching);
        if read.is_empty() || !all(&touches) {
            return Err(undecided(&touches));
        }
        // A reading of an open cut that does not stand is no part of it.
        let read: Vec<_> = read.into_iter().filter(|(_, got)| touches(*got)).collect();
        let decided = geom_core::k_stats::sealed(|| all_touch(&read, arms, faces, band));
        if *decided.look() {
            let _recorded = decided.splice();
            return Ok(Contact::Touching);
        }
        let _undecided = decided.dropped_under("F86");
        if let Some((p, _)) = read.first()
            && let Ok(norms) = norm_bounds(p)
            && let Some(f) = factors(p, arms, faces)
                .iter()
                .find(|f| is_zero(aside(|| factor_touch(f, norms, band))))
        {
            // The factor that decides it, and never one before it left
            // undecided.
            let _recorded = factor_touch(f, norms, band);
        }
        return Ok(Contact::Touching);
    };
    let keeps = |got: PieceRead| got.within(sign.flip());
    if !all(&keeps) {
        return Err(undecided(&keeps));
    }
    let parted =
        most(sign).unwrap_or_else(|| unreachable!("a piece is past the band to this side"));
    let short = !all(&|got| got.crossing() == Some(sign));
    Ok(Contact::Crossing(Crossed {
        sign,
        parted,
        short,
    }))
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
    let c = (a + b) / T::integer(2_u32);
    let tau = ((b - a) / T::integer(4_u32)).tan();
    let h = conic_about(conic, c, &Bern::line(-tau, tau));
    (h, ParamMap::HalfAngle(c, tau))
}

/// A conic about its angle `c`, over the half-angles `s` ([`conic_piece`]).
fn conic_about<T: Decide>(conic: &dyn geom::Conic<T>, c: T, s: &Bern<T>) -> Homogeneous<T> {
    let two = T::integer(2_u32);
    let (p, p1, p2) = (
        conic.point_at(c),
        conic.derivative_at(c),
        conic.second_derivative_at(c),
    );
    let s2 = s
        .times(s)
        .unwrap_or_else(|| unreachable!("the half-angle's square is of degree two at most"));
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
    Homogeneous { x, q, d }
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
            .map(Bern::of)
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
/// itself**: everywhere but where it is shown within the band, off the log
/// ([`geom_core::k_stats::steer`], ledger row F68). What is left out is
/// within the band at every member ([`spans_within`]); a tie reads it.
fn kept<T: Decide>(x: T, band: Band) -> bool {
    use geom_core::k_stats::Pick;
    let over = Margin::of(x - band.zero_width().at());
    match geom_core::k_stats::steer(ContactRead::RowSpanKept, over, "F68") {
        Pick::Positive | Pick::Tie => true,
        Pick::Negative => false,
    }
}

/// **The knot spans the edge `[ua, ub]` is read over**, first and last, and
/// where in each of those two it is read from and to, as fractions of the
/// span (`None` at its knots). Two lengths along the carrier place it: a
/// span is left out where the edge runs within the band from its own end to
/// the span's far knot, and is read from its near knot where what of it lies
/// outside the edge is within the band. Both are bounds from above
/// ([`runs_over`]), so nothing longer than the band is left out or added.
///
/// **A length not shown within the band is read as it stands** ([`kept`]).
/// A knot is no feature of the carrier, and where the edge ends beside one is
/// no question of its faces: reading a short stretch can hide no turn of
/// theirs, and leaving one out can hide only what lies within the band of
/// the edge's end.
///
/// # Errors
///
/// An edge not decided to run past the band along the carrier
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

/// **A spline's nonempty knot spans, each with its greatest speed on it**,
/// in metres per unit of its parameter: what measures an edge along a spline
/// carrier or a wall's row, and what tells one along a carrier which of the
/// spans it runs over ([`RowSpans::entered`]).
struct RowSpans<T> {
    breaks: Vec<T>,
    last: Vec<usize>,
    speeds: Vec<T>,
}

/// A knot span an edge enters: the knot index `last` it starts at, the `part` of it the
/// edge covers, in its own `[0, 1]`, and that part's ends on the carrier's
/// parameter.
struct EnteredSpan<T> {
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
/// runs over** ([`RowSpans::entered`]): each span's homogeneous point `x` and weight `q` in Bernstein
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
        .zip(curve.held_weights())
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
/// cylinder, stretched by `(b/a, a/b)` along its section's axes on an
/// elliptic one; `cos²α·w − sin²α·h·a` on a cone (`h` the height over the
/// apex along the axis `a`), `ρ·cos α` times its unit normal;
/// `w + (a/c)²·h·e` on a spheroid of radii `a`, `c` about the axis `e`
/// (`h` the height over its centre), `a²` times `w/a² + e·h/c²`; and on a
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
        Surface::Cone(cone) => {
            let (s_a, c_a) = cone.slope().sin_cos();
            let axis = cone.axis();
            let (w, height) = radial(&rel(cone.apex()), axis);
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
        Surface::Spheroid { frame, radii } => {
            let axis = frame.axis();
            let q = rel(frame.origin());
            let (w, height) = radial(&q, axis);
            let ratio = radii.equatorial_radius() / radii.polar_radius();
            bvec_plus(&w, &bvec_along(axis, &height.scaled(ratio.powi(2))))
        }
        // `ab` times half the gradient of `x²/a² + y²/b²`: the radial part
        // with each component by the other semi-axis over its own.
        Surface::EllipticCylinder { frame, section } => {
            let q = rel(frame.origin());
            let (a, b) = (section.semi_u(), section.semi_v());
            let part = |e: Vec3<T>, by: T| bvec_along(e, &bvec_dot_const(&q, e).scaled(by));
            bvec_minus(
                &part(frame.u_ref(), b / a),
                &part(frame.v_ref(), T::zero() - a / b),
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
        Magnitude::Zero => Ok(Field::Meridian(centre)),
        Magnitude::Positive => Ok(signed),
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
    let (Surface::Cone(cone), [_]) = (surface, &*h.q.0) else {
        return Ok(Some(plain(g)));
    };
    let last = h.x[0].0.len() - 1;
    let (apex, axis) = (cone.apex(), cone.axis());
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
    // One side of the apex plane, up to the apex at most.
    match (side(0)?, side(last)?) {
        (Sign::Zero, Sign::Zero) | (Sign::Positive, Sign::Negative) => return Ok(None),
        (Sign::Negative, Sign::Positive) => return Ok(None),
        _ => {}
    }
    let end = |k: usize| Vec3::new(g[0].0[k], g[1].0[k], g[2].0[k]);
    Ok(Some(NormalAlong {
        gradient: bvec_const(end(0) + end(last)),
        ruling: Some(ruling(surface, h)),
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
    asked: Asked,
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
            Regular::about((&run, h.q.hull().1.powi(2), T::one()), &[], &[], band)
        } else {
            Regular::ByConstruction
        };
        let down = vec![bvec_dot(g1, g1)?, bvec_dot(g2, g2)?, run];
        let mut piece = Piece::first(origin, map, sine, (Vec::new(), down), regular);
        if spline {
            for face in [plus, minus] {
                if let Surface::Cone(cone) = face {
                    let axis = (cone.held_point(), cone.axis());
                    piece.parallels.push(Parallel::along(axis, h)?);
                }
            }
        }
        piece.rulings = [&a1, &a2]
            .into_iter()
            .filter_map(|a| a.ruling.clone())
            .collect();
        if asked == Asked::Facing {
            piece.facing = Some(Facing {
                form: bvec_dot(g1, g2)?,
                squares: piece.down[..2].to_vec(),
            });
        }
        Some(piece)
    };
    Ok(formed())
}

/// **A cone's arm along the line `h`**, a ruling ([`along`]): its parallel
/// radius is affine along
/// the ruling, zero at the apex, so over the line it is the line between
/// its values at the two ends. Held over the greater of the two
/// ([`crate::curvature_arm::ruling_arm`]).
fn ruling<T: Decide>(cone: &Surface<T>, h: &Homogeneous<T>) -> Ruling<T> {
    let last = h.x[0].0.len() - 1;
    let end = |k: usize| geom_core::Point3::new(h.x[0].0[k], h.x[1].0[k], h.x[2].0[k]);
    let (arm, [a, b]) = crate::curvature_arm::ruling_arm(cone, [end(0), end(last)]);
    Ruling {
        scale: Bern::line(a, b),
        arm,
    }
}

/// **The carrier cut into pieces** over `(t0, t1)`: a line's span whole, a
/// conic's in [`CONIC_PIECES`] equal cuts of its angle (a span of at most
/// a turn), a spline's one piece per knot span ([`nurbs_pieces`]). `None`
/// where the carrier is none of these.
fn carrier_pieces<T: Decide>(
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
    band: Band,
) -> Result<Option<Vec<SpanPiece<T>>>, Indeterminate> {
    match carrier {
        Curve3::Line(_) => Ok(Some(vec![(
            line_piece(carrier, (t0, t1)),
            ParamMap::Affine(t0, t1),
        )])),
        Curve3::Nurbs(curve) => nurbs_pieces(curve, (t0, t1), band),
        _ => Ok(carrier.conic().map(|conic| {
            let n = T::integer(CONIC_PIECES);
            let at = |k: u32| t0 + (t1 - t0) * (T::integer(k) / n);
            (0..CONIC_PIECES)
                .map(|j| conic_piece(conic, (at(j), at(j + 1))))
                .collect()
        })),
    }
}

/// **The cover of two analytic faces along a line, a conic or a spline
/// carrier** over `span` (module docs), one piece for each of
/// [`carrier_pieces`]. `None` where a face has no polynomial gradient, a
/// piece's product is not formed, or the carrier has no pieces; an error
/// where a face's field ([`field`]) or a cone's side of its apex
/// ([`along`]) is not decided.
pub(crate) fn conic_first_cut<T: Decide>(
    [plus, minus]: [&Surface<T>; 2],
    carrier: &Curve3<T>,
    span: (T, T),
    asked: Asked,
    band: Band,
) -> Option<Result<Vec<Piece<T>>, Indeterminate>> {
    let read = || -> Result<Option<Vec<Piece<T>>>, Indeterminate> {
        let faces = [
            (plus, field(plus, carrier, band)?),
            (minus, field(minus, carrier, band)?),
        ];
        let spline = matches!(carrier, Curve3::Nurbs(_));
        let Some(cuts) = carrier_pieces(carrier, span, band)? else {
            return Ok(None);
        };
        let pieces = cuts
            .into_iter()
            .zip(0..)
            .map(|((h, map), j)| gradient_piece(j, map, faces, (&h, spline), asked, band))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(pieces.into_iter().collect())
    };
    read().transpose()
}

/// **Whether two analytic faces' outward normals agree along all of
/// `span`**: `G₊·G₋ > 0`, each face's normal field ([`Field`]) turned
/// outward by its sense, a Bernstein form over each piece of the carrier
/// as the sine is, over the fields' own norms. It is an open condition, so
/// a spline carrier's fit proves it as a line does. `None` where the
/// identity means does not reach the pair ([`conic_reaches`]). An error says
/// nothing of the faces: the normals oppose somewhere, or are not read to
/// agree. A piece and its two halves are two attempts at one question
/// ([`crate::edge_wedge::runs_on_in_turn`]), so a piece that its halves carry
/// leaves nothing on the record.
pub(crate) fn normals_agree<T: Decide>(
    [plus, minus]: [crate::SideFace<'_, T>; 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arm: Lever<T>,
    band: Band,
) -> Option<Result<(), AttemptEnd>> {
    if !conic_reaches([plus.surface, minus.surface], carrier) {
        return None;
    }
    let turn = if plus.sense == minus.sense {
        T::one()
    } else {
        -T::one()
    };
    let pieces = || -> Result<Vec<[Bern<T>; 3]>, AttemptEnd> {
        let f1 = field(plus.surface, carrier, band)?;
        let f2 = field(minus.surface, carrier, band)?;
        let gradient = |surface, of, h: &_| -> Result<_, AttemptEnd> {
            Ok(along(surface, of, h, band)?
                .ok_or(AttemptEnd::Unsettled)?
                .gradient)
        };
        carrier_pieces(carrier, span, band)?
            .ok_or(AttemptEnd::Unsettled)?
            .into_iter()
            .map(|(h, _)| {
                let g1 = gradient(plus.surface, f1, &h)?;
                let g2 = gradient(minus.surface, f2, &h)?;
                let dot = |a, b| bvec_dot(a, b).ok_or(AttemptEnd::Unsettled);
                Ok([dot(&g1, &g2)?.scaled(turn), dot(&g1, &g1)?, dot(&g2, &g2)?])
            })
            .collect()
    };
    let mut spent = 0;
    Some(pieces().and_then(|pieces| {
        pieces
            .iter()
            .try_for_each(|piece| piece_agrees(piece, 0, &mut spent, (arm, band)))
    }))
}

/// [`normals_agree`] over one piece, its `[G₊·G₋, G₊·G₊, G₋·G₋]`, whole or
/// halved at most `SIDE_DEPTH − depth` times more, `spent` counting the pieces
/// read.
fn piece_agrees<T: Decide>(
    piece: &[Bern<T>; 3],
    depth: u8,
    spent: &mut usize,
    (arm, band): (Lever<T>, Band),
) -> Result<(), AttemptEnd> {
    #[derive(Clone, Copy)]
    enum Read {
        Whole,
        Halves,
    }
    crate::edge_wedge::runs_on_in_turn([Read::Whole, Read::Halves], |read| match read {
        Read::Whole => {
            *spent += 1;
            let [product, n1, n2] = piece;
            let least = product.hull().0 / (n1.hull().1 * n2.hull().1).sqrt();
            let least = Margin::levered(least, arm).hull_bound();
            Ok(crate::dihedral::decide_positive(
                crate::WedgeRead::RunsOn,
                least,
                band,
            )?)
        }
        Read::Halves => {
            if depth == SIDE_DEPTH || *spent >= READS {
                return Err(AttemptEnd::Unsettled);
            }
            let [(a0, a1), (b0, b1), (c0, c1)] = piece.each_ref().map(Bern::halves);
            [[a0, b0, c0], [a1, b1, c1]]
                .iter()
                .try_for_each(|half| piece_agrees(half, depth + 1, spent, (arm, band)))
        }
    })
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
                | Surface::Spheroid { .. }
                | Surface::Cylinder { .. }
                | Surface::EllipticCylinder { .. }
                | Surface::Cone(_)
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

/// **How far `carrier` keeps from an axis over `(t0, t1)`**, from
/// below and from above: the carrier's distance from the axis through
/// `on` along the unit `axis`, bounded on the carrier's own pieces (a
/// line's span whole, a conic's [`CONIC_PIECES`] cuts, a spline's every
/// knot span whole, which holds the span's) by the hulls of its square's
/// numerator and denominator. `None` for a carrier that is none of these.
pub(crate) fn parallel_radii_along<T: Decide>(
    (on, axis): (geom_core::Point3<T>, Vec3<T>),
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
        .map(|h| Some(Parallel::along((on, axis), h)?.bounds()))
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
        let (control, weights) = (self.chart.control(), self.chart.held_weights());
        (0..nu)
            .map(|i| {
                let (p, w) = (control[i * nv + j], weights[i * nv + j]);
                [p.x * w, p.y * w, p.z * w, w]
            })
            .collect()
    }

    /// The `v`-start row as a curve.
    fn row_curve(&self) -> Option<geom::NurbsCurve3<T>> {
        let nv = self.chart.control_counts().1;
        geom::NurbsCurve3::new(
            self.chart.knot_values_u().clone(),
            self.chart.control().iter().step_by(nv).copied().collect(),
            self.chart
                .held_weights()
                .iter()
                .step_by(nv)
                .copied()
                .collect(),
        )
        .ok()
    }
}

/// A span's sine, with the forms over its norms above and below, and
/// the squares of the numerators those norms are of: the row's
/// derivative `tangent` and each chart's normal along it.
struct Forms<T> {
    /// The numerator of the cosine between the normals, where asked.
    facing: Option<Bern<T>>,
    sine: Bern<T>,
    up: Vec<Bern<T>>,
    down: Vec<Bern<T>>,
    tangent: Bern<T>,
    normals: Vec<Bern<T>>,
    /// What the way the faces meet is told from where it changes: the
    /// derivative along the edge, and each face's normal, the plus face's
    /// first.
    along: (BVec<T>, [Along<T>; 2]),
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

/// **How a wall's image runs along its row**, which runs with the edge
/// ([`PosedRow`]).
enum Run<T> {
    /// At a constant rate.
    Line,
    /// An arc rim's ([`crate::Pcurve::IsoArc`]): the row's knot span `j` is
    /// the sub-arc `j` of an arc that starts at `start`.
    Arc {
        start: T,
        /// The sweep of each sub-arc.
        sweep: T,
        /// Each sub-arc's skew ([`crate::pcurve_cache::iso_arc_skew`]);
        /// empty where the row's end weights are one.
        skews: Vec<T>,
    },
}

/// Where an edge's parameter lies in one knot span of a wall's row
/// ([`PosedRow::place`]).
struct Place<T> {
    /// In the span's own `[0, 1]`.
    at: T,
    /// The denominator of an arc rim's map there ([`Bend`]).
    bend: Option<T>,
}

/// **An arc rim's row, read in the edge's half-angle.** On a stretch of the
/// edge from `a` to `b`, with `y ∈ [0, 1]` its own parameter
/// ([`conic_piece`]), `z = tan(φ/2) = tan((b − a)/4)·(2y − 1)` is linear in
/// `y`, `φ` the angle from the stretch's middle. In the sub-arc whose middle
/// is `m` and whose sweep is `h`, the row's place is `σ = λs/(λs + 1 − s)`
/// with `s = ½ + tan((t − m)/2)/(2·tan(h/4))`
/// ([`crate::pcurve_cache::sub_arc_place`]). By the tangent of a sum
/// `tan((t − m)/2) = (z + A)/(1 − A·z)`, `A` a constant of the stretch, so
/// `σ` is a quotient of two functions linear in `y`, over
/// `E = (1 − A·z)·(λs + 1 − s)`.
///
/// `1 − A·z` is `cos((t − m)/2)` over the same positive constant at both
/// ends, so `E` is `cos((t − m)/2)·(λs + 1 − s)` there up to that constant.
/// **`E` is linear, so where it is positive at both ends it is positive all
/// along**, and the place of `t` in the stretch's part of the span is
/// `r·y/(1 − y + r·y)`, `r = E(b)/E(a) > 0`. A form of degree `n` over that
/// part, its coefficient `k` times `rᵏ`, is then the form along the edge
/// times `(1 − y + r·y)ⁿ`, a positive factor: a wall's direction and weight
/// keep their quotient, and no sign moves. [`Regular::about`] decides both
/// ends positive, over a box at every member.
#[derive(Clone, Copy, Debug)]
struct Bend<T>([T; 2]);

impl<T: Real> Bend<T> {
    /// `form` over the wall's part of the span, along the edge.
    fn along(self, form: Bern<T>) -> Bern<T> {
        let r = self.0[1] / self.0[0];
        let mut power = T::one();
        Bern::of(form.0.iter().map(|&c| {
            let c = c * power;
            power = power * r;
            c
        }))
    }
}

/// **A wall's row, run along the edge**: its chart posed so the row is
/// its `v`-start ([`Posed`]) and its `u` increases with the edge's
/// parameter.
struct PosedRow<T: Real> {
    row: Posed<T>,
    run: Run<T>,
    /// The row's breakpoints on the edge's parameter, increasing.
    breaks: Vec<T>,
    /// The direction `D` the wall leaves the edge in, over each of the
    /// row's knot spans: the chart's derivative across the row, its
    /// numerator over the row's weight squared. How the row itself runs is
    /// not kept, since it is never read as the edge's (module docs).
    leaves: Vec<BVec<T>>,
    /// Whether the chart leaves the row nowhere at its start and at its end
    /// ([`one_point`]).
    corners: [bool; 2],
    /// The row's weight over each of its knot spans.
    weights: Vec<Bern<T>>,
    /// Each other row of the net, from the next on, over each knot span: its
    /// offset from the row, over both their weights, and its own weight.
    others: Vec<Vec<HomogeneousSpan<T>>>,
    /// The row's weight times the next one's, over each of its knot spans.
    /// `leaves` over it is the way from the row to the next one, a distance:
    /// over the row's weight squared it would be that times the quotient of the
    /// two weights, which no point of the wall need show.
    weight_products: Vec<Bern<T>>,
}

impl<T: Decide> PosedRow<T> {
    /// `chart` along `image`, or `None` where the image is no iso line or
    /// arc rim along a domain side of it, or a product is past the degree it
    /// is exact at.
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
        use crate::pcurve_cache::{iso_arc_g, iso_arc_skew, iso_arc_spans};
        let place = |t: T| match image {
            crate::Pcurve::IsoLine { at0, rate, .. } => Some(*at0 + *rate * t),
            crate::Pcurve::IsoArc {
                g0,
                gd,
                t0,
                angle,
                breaks,
                ends,
                ..
            } => Some(*g0 + *gd * iso_arc_g(t, *t0, *angle, breaks, ends)),
            _ => None,
        };
        let ends = (place(t0)?, place(t1)?);
        let row = Posed::of(chart, image)?;
        let RowSpans { breaks, speeds, .. } = RowSpans::of(&row.row_curve()?)?;
        let Posed { chart, flips } = row;
        let run = run_between(&breaks, &speeds, ends);
        let way = match crate::dihedral::decide_nonzero(ContactRead::RowWay, Margin::of(run), band)
        {
            Ok(way) => way,
            Err(cause) => return Some(Err(cause.erased())),
        };
        let (chart, backwards) = match way {
            NonzeroSign::Positive => (chart, false),
            NonzeroSign::Negative => (chart.reversed_u(), true),
        };
        let row = Posed {
            chart,
            flips: flips != backwards,
        };
        let knots = row.chart.knot_values_u();
        let zero = T::zero();
        let (run, breaks) = match image {
            crate::Pcurve::IsoLine { at0, rate, .. } => {
                let (at0, rate) = if backwards {
                    (zero - *at0, zero - *rate)
                } else {
                    (*at0, *rate)
                };
                let on_edge = knots.breakpoints().map(|u| (u - at0) / rate).collect();
                (Run::Line, on_edge)
            }
            crate::Pcurve::IsoArc {
                t0,
                angle,
                breaks,
                ends,
                ..
            } => {
                // The image's certificate holds the row to one knot span a
                // sub-arc, evenly run, and its end weights to `ends`.
                let count = iso_arc_spans(breaks);
                if count == 0 || knots.breakpoints().count() != count + 1 {
                    return None;
                }
                let sweep = *angle / T::integer(count);
                let on_edge = (0..=count).map(|j| *t0 + T::integer(j) * sweep).collect();
                let run = Run::Arc {
                    start: *t0,
                    sweep,
                    skews: ends.windows(2).map(|w| iso_arc_skew(w[0], w[1])).collect(),
                };
                (run, on_edge)
            }
            _ => return None,
        };
        let on = spans_whole(knots, &row.row(0))?;
        let offsets = |j: usize| -> Option<Vec<HomogeneousSpan<T>>> {
            on.iter()
                .zip(spans_whole(knots, &row.row(j))?)
                .map(|((a0, w0), (a, w))| {
                    let off = bvec_minus(&bvec_times(&a, w0)?, &bvec_times(a0, &w)?);
                    Some((off, w))
                })
                .collect()
        };
        let rows = row.chart.control_counts().1;
        let others = (1..rows).map(offsets).collect::<Option<Vec<_>>>()?;
        let leaves = others.first()?.iter().map(|(d, _)| d.clone()).collect();
        let across = |i: usize| {
            let control = row.chart.control();
            one_point(&control[i * rows], &control[i * rows + 1])
        };
        let corners = [across(0), across(row.chart.control_counts().0 - 1)];
        let weight_products = on
            .iter()
            .zip(others.first()?)
            .map(|((_, w0), (_, w1))| w0.times(w1))
            .collect::<Option<_>>()?;
        Some(Ok(Self {
            row,
            run,
            breaks,
            leaves,
            corners,
            others,
            weights: on.into_iter().map(|(_, w)| w).collect(),
            weight_products,
        }))
    }

    /// Whether `stretch`, over the part `k` of this row, starts at the row's
    /// start and the wall leaves it nowhere there, and whether it ends so at
    /// its end.
    fn corners_of(&self, k: usize, stretch: &Stretch<T>) -> [bool; 2] {
        let part = &stretch.parts[k];
        let [start, finish] = part.ends.map(|at| at.is_none());
        [
            self.corners[0] && start && part.span == 0,
            self.corners[1] && finish && part.span + 1 == self.leaves.len(),
        ]
    }

    /// **How many of the row's `D`s the chart's rate across it comes to over
    /// the chart's whole width**: `p·W / h`, its degree there times its width
    /// over its first knot span. The rate at the row is `p·D / h`, so a net
    /// row that is close by only because its knot span is short leaves the
    /// chart as steep, and its normal as sound, as one far off.
    fn widths(&self) -> T {
        let across = self.row.chart.knot_values_v();
        let mut at = across.breakpoints();
        let (first, last) = (at.next(), across.breakpoints().last());
        match (first, at.next(), last) {
            (Some(first), Some(next), Some(last)) => {
                T::integer(across.degree()) * (last - first) / (next - first)
            }
            _ => unreachable!("a chart's knots run over a span"),
        }
    }

    /// Where the edge's parameter `t` lies in the row's knot span `j`.
    fn place(&self, j: usize, t: T) -> Place<T> {
        let Run::Arc {
            start,
            sweep,
            skews,
        } = &self.run
        else {
            return Place {
                at: fraction(&self.breaks, j, t),
                bend: None,
            };
        };
        let half = T::from_f64(0.5);
        let phi = t - (*start + (T::integer(j) + half) * *sweep);
        let tan_q = crate::edge_nurbs::sub_arc_tan_quarter(*sweep);
        let (at, under) = crate::pcurve_cache::sub_arc_place(phi, tan_q, skews.get(j).copied());
        Place {
            at,
            bend: Some((phi * half).cos() * under),
        }
    }

    /// The denominators of an arc rim's map over its knot span `j`, at the
    /// stretch's ends `at`, each `None` at the span's own breakpoint. `None`
    /// where the map is affine, as a line's is, and as an arc rim's at one
    /// end weight is over a whole sub-arc.
    fn bend(&self, j: usize, at: [Option<T>; 2]) -> Option<Bend<T>> {
        let Run::Arc { sweep, skews, .. } = &self.run else {
            return None;
        };
        let skew = skews.get(j).copied();
        if at.iter().all(Option::is_none) {
            return skew.map(|skew| Bend([T::one(), skew]));
        }
        let own = (*sweep * T::from_f64(0.25)).cos();
        let ends = [own, skew.map_or(own, |skew| own * skew)];
        Some(Bend(core::array::from_fn(|end| {
            at[end]
                .and_then(|t| self.place(j, t).bend)
                .unwrap_or(ends[end])
        })))
    }
}

/// Where `t` lies between breakpoint `j` of `breaks` and the next.
fn fraction<T: Real>(breaks: &[T], j: usize, t: T) -> T {
    (t - breaks[j]) / (breaks[j + 1] - breaks[j])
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
/// on its parameter, its greatest speed between each two of them, and its
/// polynomials.
struct EdgeSpans<'a, T: Real> {
    breaks: Vec<T>,
    speeds: Vec<T>,
    curve: EdgeCurve<'a, T>,
}

enum EdgeCurve<'a, T: Real> {
    /// Its homogeneous point and its derivative's numerator between each two
    /// breakpoints.
    Spans(Vec<EdgeSpan<T>>),
    /// A circle, a polynomial in the half-angle about the middle of each
    /// stretch ([`conic_piece`]), and the edge's sweep.
    Arc(&'a geom::Circle<T>, T),
}

struct EdgeSpan<T> {
    point: HomogeneousSpan<T>,
    tangent: BVec<T>,
    /// Which power of the point's weight `tangent` is over: a spline's
    /// derivative is over its square, a circle's by its angle over the first.
    over: i32,
    /// How long the edge is in the parameter `tangent` is a derivative by.
    edges: T,
}

impl<'a, T: Decide> EdgeSpans<'a, T> {
    /// Where the length of the edge from `from` to `to`, signed, lies
    /// against the band ([`ContactRead::RowSpan`]).
    fn place(&self, from: T, to: T, band: Band) -> Result<geom_core::Sign, Indeterminate> {
        let run = run_between(&self.breaks, &self.speeds, (from, to));
        crate::dihedral::decide(ContactRead::RowSpan, Margin::of(run), band)
            .map_err(Escalation::erased)
    }

    /// The edge over `stretch`, and the map of its parameter.
    fn over(&self, stretch: &Stretch<T>) -> (EdgeSpan<T>, ParamMap<T>) {
        match &self.curve {
            EdgeCurve::Spans(spans) => {
                let span = &spans[stretch.parts[0].span];
                let on = EdgeSpan {
                    point: (
                        stretch.restrict_vec(0, &span.point.0),
                        stretch.restrict(0, &span.point.1),
                    ),
                    tangent: stretch.restrict_vec(0, &span.tangent),
                    over: span.over,
                    edges: span.edges,
                };
                (on, ParamMap::Affine(stretch.ends.0, stretch.ends.1))
            }
            EdgeCurve::Arc(circle, sweep) => {
                let (piece, map) = conic_piece(*circle, stretch.ends);
                let on = EdgeSpan {
                    point: (piece.x, piece.q),
                    tangent: piece.d,
                    over: 1,
                    edges: *sweep,
                };
                (on, map)
            }
        }
    }

    /// Whether a row that runs as `run` is read along this curve: an arc
    /// rim's place is a quotient of linear functions in a circle's
    /// half-angle, and a constant rate's in the parameter of a line or a
    /// spline, and neither in the other's.
    fn takes(&self, run: &Run<T>) -> bool {
        matches!(
            (&self.curve, run),
            (EdgeCurve::Spans(_), Run::Line) | (EdgeCurve::Arc(..), Run::Arc { .. })
        )
    }

    /// `carrier` over the edge `(t0, t1)`: a line or a circle over the edge
    /// alone, a spline on its own knot spans. `None` for a carrier of
    /// another kind, along which no chart's row is read.
    fn of(carrier: &'a Curve3<T>, (t0, t1): (T, T)) -> Option<Self> {
        match carrier {
            Curve3::Circle(circle) => Some(Self {
                breaks: vec![t0, t1],
                speeds: vec![circle.radius()],
                curve: EdgeCurve::Arc(circle, t1 - t0),
            }),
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
                    curve: EdgeCurve::Spans(vec![EdgeSpan {
                        point: (point, Bern::constant(T::one())),
                        tangent: bvec_const(dir),
                        over: 2,
                        edges: t1 - t0,
                    }]),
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
                    over: 2,
                    edges: edge / (ends[1] - ends[0]),
                })
            })
            .collect::<Option<_>>()?;
        Some(Self {
            breaks,
            speeds,
            curve: EdgeCurve::Spans(spans),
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
    /// Whether the curves' spans from here to the next cut, which is the next
    /// place of one run, are laid on each other ([`cuts_along`]).
    laid: bool,
}

/// **Whether `a` and `b` are one point at every member of a box**: one
/// stored point ([`geom_core::bit_identity::one_stored_point`]), whose
/// coordinates' differences are exactly zero. Two equal boxes are one stored
/// point and hold two.
fn one_point<T: Real>(a: &geom_core::Point3<T>, b: &geom_core::Point3<T>) -> bool {
    let off = *a - *b;
    geom_core::bit_identity::one_stored_point(a, b)
        && [off.x, off.y, off.z]
            .into_iter()
            .all(geom_core::is_exact_zero)
}

/// **The direction `D` a wall leaves the edge in over a stretch, `leaves`,
/// with the factor that vanishes at each of `corners` divided out**
/// ([`PosedRow::corners_of`]).
///
/// Where the wall's first two control points across the row are one point at
/// an end of it, `D`'s coefficient there is nothing: `D = y·E`, `y` the place
/// along the stretch from that end, from 0 to 1, and `E` a polynomial a
/// degree lower. `y` is positive but at the corner, so the angle read by `E`
/// is the one read by `D` everywhere else, and at the corner it is the
/// angle's limit, where `D` has none. `E` keeps its length there, so how far
/// the faces lean beside an apex is bounded by its coefficients as it is
/// along the rest of the edge, and the bound of a piece at the corner is one
/// of every point of it.
fn clear_of_corners<T: Real>(leaves: BVec<T>, corners: [bool; 2]) -> BVec<T> {
    [End::Start, End::Finish]
        .into_iter()
        .zip(corners)
        .filter(|&(_, corner)| corner)
        .fold(leaves, |leaves, (end, _)| {
            leaves.map(|c| c.without_zero_at(end))
        })
}

/// Whether two places on the edge are one number, not only one within the
/// band.
fn one_place<T: Real>(a: T, b: T) -> bool {
    geom_core::is_exact_zero(a - b)
}

/// The lesser of two places and the greater, each itself where they are one.
fn least_and_most<T: Real>((lo, hi): (T, T), (a, b): (T, T)) -> (T, T) {
    let least = if one_place(lo, a) { lo } else { lo.min(a) };
    let most = if one_place(hi, b) { hi } else { hi.max(b) };
    (least, most)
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
fn gathered<T: Decide>(edge: &EdgeSpans<'_, T>, curves: &[Vec<T>], band: Band) -> Vec<Cut<T>> {
    use geom_core::Sign;
    let place = |from: T, to: T| {
        geom_core::k_stats::sealed(|| edge.place(from, to, band))
            .splice_where(Result::is_ok)
            .ok()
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
            laid: false,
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
            (cut.t, cut.upto) = least_and_most((last.t, last.upto), (cut.t, cut.upto));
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
/// decided within the band.** A cut says which stretches are read and moves
/// no curve: it runs from its first breakpoint to its last, and what lies
/// between, which the band holds, is passed over as a vertex is. Read in
/// the order the breakpoints fall in, that sliver would pair one wall
/// before a kink with the other past it, a crease no wider than the band.
///
/// **Two breakpoints of one curve inside the edge are never one cut**, so
/// no span of a curve there is passed over, however short. Where several of
/// one curve lie together within the band ([`gathered`]), each is one cut
/// with the other curves' of the same place in the run, counted from the
/// run's start, or from its end where the curves end there. **Inside such a
/// run alone the curves' spans are laid on each other**, each whole, though
/// one may lie past the other: a run is no longer than the band, and two
/// walls that climb in it together would otherwise each climb beside the
/// other's flat. Where the curves have not as many breakpoints each, no one
/// of one is another's, and the cut is open ([`stretches`]).
///
/// `curves` ends with the edge's own two ends. **A run that holds one of
/// them is one cut whole**: it is decided within the band end to end, so it
/// is at the edge's vertex, and the spans in it are the vertex's.
fn cuts_along<T: Decide>(edge: &EdgeSpans<'_, T>, curves: &[Vec<T>], band: Band) -> Vec<Cut<T>> {
    let mut cuts = Vec::new();
    for cut in gathered(edge, curves, band) {
        let held: Vec<(usize, usize, usize)> = cut
            .of
            .iter()
            .enumerate()
            .filter_map(|(k, of)| of.map(|(first, last)| (k, first, last)))
            .collect();
        let most = held.iter().map(|(_, a, b)| b - a + 1).max().unwrap_or(0);
        let vertex = cut.of.last().is_some_and(Option::is_some);
        if cut.open || most == 1 || vertex {
            cuts.push(cut);
            continue;
        }
        let ends = |&(k, _, last): &(usize, usize, usize)| last + 1 == curves[k].len();
        let level = |&(_, first, last): &(usize, usize, usize)| last - first + 1 == most;
        // Curves that start here line up by their starts, and curves that
        // end here by their ends; a curve that does neither has to have as
        // many breakpoints as any.
        let starting = held.iter().all(|h| h.1 == 0 || level(h));
        let ending = held.iter().all(|h| ends(h) || level(h));
        if !(starting || ending) {
            cuts.push(Cut { open: true, ..cut });
            continue;
        }
        for place in 0..most {
            let mut of = vec![None; curves.len()];
            let mut at: Option<(T, T)> = None;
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
                    let here = (curves[k][j], curves[k][j]);
                    at = Some(at.map_or(here, |at| least_and_most(at, here)));
                }
            }
            let (t, upto) = at.unwrap_or((cut.t, cut.upto));
            cuts.push(Cut {
                t,
                upto,
                open: false,
                of,
                laid: place + 1 < most,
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
    /// For each curve, its part of one of its knot spans.
    parts: Vec<Part<T>>,
    /// The reading of a cut it is part of, where it says nothing by itself
    /// ([`Piece::open`]).
    open: Option<Reading>,
}

/// The part of one knot span of a curve that a stretch covers.
struct Part<T> {
    span: usize,
    /// Where in it the stretch starts and ends, in the span's own `[0, 1]`,
    /// `None` at its own breakpoint.
    ends: [Option<T>; 2],
    /// An arc rim's map over it.
    bend: Option<Bend<T>>,
}

impl<T: Decide> Stretch<T> {
    /// `form`, over curve `k`'s whole span, on the stretch, up to a positive
    /// factor along an arc rim ([`Bend`]).
    fn restrict(&self, k: usize, form: &Bern<T>) -> Bern<T> {
        let Part {
            ends: [from, to],
            bend,
            ..
        } = self.parts[k];
        let cut = if from.is_none() && to.is_none() {
            form.clone()
        } else {
            form.over(from.unwrap_or_else(T::zero), to.unwrap_or_else(T::one))
        };
        match bend {
            Some(bend) => bend.along(cut),
            None => cut,
        }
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
/// band the cut is open. Every other stretch is read, however short: a wall can turn as far over a short one
/// as over a long one.
///
/// **A stretch stops at a cut's first breakpoint and starts at its last,
/// each curve at its own place there**: its breakpoint where that is the
/// same number, else the place in its span. A wall read from its own
/// breakpoint in the other's stead would be moved along the edge, and one
/// that turns, or whose edge does, would lean by what it turns over the
/// move, which no band bounds.
///
/// Across an open cut, which is no one place, every pairing of the spans its
/// curves keep to there is read over all of it ([`pairings`]), so whichever
/// order the breakpoints fall in is among them.
///
/// **Across a run whose places are each one number** the curves' spans lie on
/// each other, and are read as they lie. **Across one whose places are not**,
/// laying them so moves a curve by less than the band, and it would lean by
/// what it turns over that move. So the run is read both ways, laid and by
/// every pairing, and stands where one of the two reads as the stretches on
/// either side do ([`stands`]): the pairings where the surface goes on
/// through its knots, and the laid spans where the walls climb there
/// together. No arc rim has a run inside the edge: its joints are evenly
/// spaced, so where two lie within the band every one is gathered with them,
/// up to the edge's ends.
///
/// # Errors
///
/// Where an open cut has more pairings than are read
/// ([`ContactRead::RowPairings`]). An edge that its two vertices leave
/// nothing of between them has no stretch, and an empty cover is no class
/// ([`decide_cover`]).
fn stretches<T: Decide>(
    edge: &EdgeSpans<'_, T>,
    rows: &[&PosedRow<T>],
    (t0, t1): (T, T),
    band: Band,
) -> Result<Vec<Stretch<T>>, Indeterminate> {
    let curves: Vec<Vec<T>> = core::iter::once(edge.breaks.clone())
        .chain(rows.iter().map(|row| row.breaks.clone()))
        .chain([vec![t0, t1]])
        .collect();
    let whole = curves.len() - 1;
    // Curve `k`'s part of its span `j` between two places on the edge, each
    // `None` at the span's own breakpoint. The rows follow the edge's curve.
    let part = |k: usize, j: usize, at: [Option<T>; 2]| {
        let row = k.checked_sub(1).and_then(|k| rows.get(k));
        Part {
            span: j,
            ends: at.map(|t| {
                t.map(|t| row.map_or_else(|| fraction(&curves[k], j, t), |row| row.place(j, t).at))
            }),
            bend: row.and_then(|row| row.bend(j, at)),
        }
    };
    // Two places on the edge as curve `k`'s span `j` has them.
    let true_part = |k: usize, j: usize, at: [T; 2]| {
        let own = [curves[k][j], curves[k][j + 1]];
        part(
            k,
            j,
            [0, 1].map(|end| (!one_place(at[end], own[end])).then_some(at[end])),
        )
    };
    // The curves' spans between two places of a run, as they are laid on each
    // other: each whole between its own breakpoints there.
    let laid_part = |k: usize, j: usize, [from, to]: [&Cut<T>; 2]| {
        let own = [from.of[k] == Some((j, j)), to.of[k] == Some((j + 1, j + 1))];
        let at = [from.t, to.t];
        part(k, j, [0, 1].map(|end| (!own[end]).then_some(at[end])))
    };
    let cuts = cuts_along(edge, &curves, band);
    let unread = |name| crate::dihedral_side::unread(name, band);
    // The span each curve keeps to past the cuts read so far: that of its
    // last breakpoint.
    let mut at: Vec<Option<usize>> = vec![None; curves.len()];
    let mut read = Vec::new();
    // Whether the run being read lays a curve where it does not lie, and
    // where it starts.
    let mut moved: Option<usize> = None;
    for (i, cut) in cuts.iter().enumerate() {
        let on_edge = at[whole] == Some(0) || cut.of[whole].is_some();
        let starts = cut.laid && !(i > 0 && cuts[i - 1].laid);
        if starts {
            let run = whole_run(&cuts[i..]);
            moved = run.open.then_some(i);
            if run.open && on_edge {
                read.extend(
                    pairings(&run, &curves, &at, &true_part, i)
                        .ok_or_else(|| unread(ContactRead::RowPairings))?,
                );
            }
        }
        if cut.open && on_edge {
            read.extend(
                pairings(cut, &curves, &at, &true_part, i)
                    .ok_or_else(|| unread(ContactRead::RowPairings))?,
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
        let ends = (if cut.laid { cut.t } else { cut.upto }, next.t);
        let over = |(k, at): (usize, &Option<usize>)| {
            let j = (*at)?;
            Some(if cut.laid {
                laid_part(k, j, [cut, next])
            } else {
                true_part(k, j, [ends.0, ends.1])
            })
        };
        // Every curve holds the edge whole, so it has a span on the edge.
        let parts: Option<Vec<_>> = at.iter().enumerate().map(over).collect();
        let run = moved.filter(|_| cut.laid);
        read.push(Stretch {
            ends,
            parts: parts.ok_or_else(|| unread(ContactRead::RowSpan))?,
            open: run.map(|cut| Reading { cut, laid: true }),
        });
    }
    Ok(read)
}

/// The run whose first place `cuts` starts with, as one cut, open where one
/// of its places is not one number.
fn whole_run<T: Decide>(cuts: &[Cut<T>]) -> Cut<T> {
    let places = 1 + cuts.iter().take_while(|cut| cut.laid).count();
    let mut run = cuts[0].clone();
    for cut in &cuts[..places] {
        run.open |= !one_place(cut.t, cut.upto);
        (run.t, run.upto) = least_and_most((run.t, run.upto), (cut.t, cut.upto));
        for (of, here) in run.of.iter_mut().zip(&cut.of) {
            *of = match (*of, *here) {
                (Some((first, _)), Some((_, last))) => Some((first, last)),
                (one, other) => one.or(other),
            };
        }
    }
    run
}

/// The most pairings read across one open cut. Two walls and the edge, with
/// a breakpoint each, have six, and with two spans of each wall's there,
/// sixteen. Past this the cut is a run of many spans each about the band
/// long, whose pairings grow as the product of their numbers, and they are
/// not read.
// work-bound: unsettled — the cut escalates as unread, and a body at rest stands on that without a word (work/scalar/a-body-stands-whose-edge-check-4-ran-out-of-work-on)
const PAIRINGS: usize = 64;

/// **Every pairing, over the open `cut`, of the spans its curves keep to
/// there**, each from the span before its first breakpoint in the cut to
/// the one past its last, but the two that are all before or all past, which
/// the stretches beside the cut read. A curve with no breakpoint there keeps
/// to its span of `at`. `index` is the cut's place among the edge's. `None`
/// past [`PAIRINGS`], or where a curve has no
/// span there.
fn pairings<T: Decide>(
    cut: &Cut<T>,
    curves: &[Vec<T>],
    at: &[Option<usize>],
    part: &dyn Fn(usize, usize, [T; 2]) -> Part<T>,
    index: usize,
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
        let over = |(k, &(a, b)): (usize, &(usize, usize))| {
            let j = a + pick % (b - a + 1);
            pick /= b - a + 1;
            part(k, j, [cut.t, cut.upto])
        };
        Stretch {
            ends: (cut.t, cut.upto),
            parts: ranges.iter().enumerate().map(over).collect(),
            open: Some(Reading {
                cut: index,
                laid: false,
            }),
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
/// `None` where an image is neither an iso line nor an arc rim along a
/// domain side of its chart, or does not run as the carrier is read
/// ([`EdgeSpans::takes`]).
///
/// # Errors
///
/// Which way an image runs along its row, or the place of a breakpoint,
/// in band.
pub(crate) fn net_cover<T: Decide>(
    [(plus, image_plus), (minus, image_minus)]: [Wall<'_, T>; 2],
    carrier: &Curve3<T>,
    span: (T, T),
    asked: Asked,
    band: Band,
) -> Option<Result<Vec<Piece<T>>, Indeterminate>> {
    let (HeldImage(image_plus), HeldImage(image_minus)) = (image_plus, image_minus);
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
    if !(edge.takes(&plus.run) && edge.takes(&minus.run)) {
        return None;
    }
    Some(net_pieces(
        &edge,
        &plus,
        Partner::Row(&minus),
        span,
        asked,
        band,
    ))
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
    (chart, HeldImage(image)): Wall<'_, T>,
    (normal, origin): (Vec3<T>, geom_core::Point3<T>),
    plane_plus: bool,
    carrier: &Curve3<T>,
    span: (T, T),
    asked: Asked,
    band: Band,
) -> Option<Result<Vec<Piece<T>>, Indeterminate>> {
    let edge = EdgeSpans::of(carrier, span)?;
    let row = match PosedRow::of(chart, image, span, band)? {
        Ok(row) => row,
        Err(cause) => return Some(Err(cause)),
    };
    if !edge.takes(&row.run) {
        return None;
    }
    let partner = Partner::Plane {
        normal,
        origin: Vec3::new(origin.x, origin.y, origin.z),
        plus: plane_plus,
    };
    Some(net_pieces(&edge, &row, partner, span, asked, band))
}

/// **A stretch of an edge decided on a plane**: its distance's numerator
/// and its weight, each bounded over the stretch, read as one bound, the
/// numerator's hull over the least weight; or the numerator `off`, zero as
/// a form.
///
/// # Errors
///
/// Where the stretch is not decided within the band of the plane.
fn on_plane<T: Decide>(
    [(lo, hi), (least, _)]: [(T, T); 2],
    off: &Bern<T>,
    band: Band,
) -> Result<(), Indeterminate> {
    let gap = lo.abs().max(hi.abs()) / least;
    let bound = || {
        let gap = Margin::of(gap).hull_bound();
        crate::dihedral::decide_magnitude(ContactRead::RowOnPlane, gap, band)
            .map_err(Escalation::erased)
    };
    let identity = |free: &dyn Fn(T) -> T| form_identity(off, free);
    match bound_or_identity(
        ContactRead::RowOnPlane,
        bound,
        Some(&identity),
        || Some(gap),
        band,
    )? {
        Magnitude::Zero => Ok(()),
        Magnitude::Positive => Err(crate::dihedral_side::unread(ContactRead::RowOnPlane, band)),
    }
}

fn net_pieces<T: Decide>(
    edge: &EdgeSpans<'_, T>,
    plus: &PosedRow<T>,
    partner: Partner<'_, T>,
    span: (T, T),
    asked: Asked,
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
        let (on_edge, map) = edge.over(&stretch);
        if let Partner::Plane { normal, origin, .. } = &partner {
            // The edge on the plane: its distance `(a − w·o)·n / w`, bounded
            // over the stretch by its numerator's hull over the least
            // weight.
            let (a, w) = &on_edge.point;
            let off = bvec_dot_const(&bvec_minus(a, &bvec_along(*origin, w)), *normal);
            on_plane([off.hull(), w.hull()], &off, band)?;
        }
        let along = &on_edge.tangent;
        let products: Vec<Bern<T>> = rows
            .iter()
            .enumerate()
            .map(|(k, row)| {
                stretch.restrict(k + 1, &row.weight_products[stretch.parts[k + 1].span])
            })
            .collect();
        let normal_of = |k: usize, normal: &BVec<T>| {
            let row = rows[k];
            let weight = stretch.restrict(k + 1, &row.weights[stretch.parts[k + 1].span]);
            let over = [weight, products[k].clone()];
            Along::chart(normal, over, row.widths(), row.row.flips)
        };
        let leaves = |k: usize| {
            let row = rows[k];
            stretch.restrict_vec(k + 1, &row.leaves[stretch.parts[k + 1].span])
        };
        // `None` past the degree a product is exact at.
        let formed = |leaves: &dyn Fn(usize) -> BVec<T>| -> Option<Forms<T>> {
            let d_plus = leaves(0);
            let n_plus = bvec_cross(along, &d_plus)?;
            let tangent = bvec_dot(along, along)?;
            let normal = bvec_dot(&n_plus, &n_plus)?;
            Some(match &partner {
                Partner::Row(_) => {
                    let d_minus = leaves(1);
                    let n_minus = bvec_cross(along, &d_minus)?;
                    let other = bvec_dot(&n_minus, &n_minus)?;
                    Forms {
                        facing: match asked {
                            Asked::Contact => None,
                            Asked::Facing => Some(bvec_dot(&n_plus, &n_minus)?),
                        },
                        sine: bvec_dot(along, &bvec_cross(&d_plus, &d_minus)?)?,
                        up: vec![tangent.clone()],
                        down: vec![normal.clone(), other.clone()],
                        tangent,
                        normals: vec![normal, other],
                        along: (
                            along.clone(),
                            [normal_of(0, &n_plus), normal_of(1, &n_minus)],
                        ),
                    }
                }
                Partner::Plane {
                    normal: n,
                    plus: plane_plus,
                    ..
                } => Forms {
                    facing: (asked == Asked::Facing).then(|| bvec_dot_const(&n_plus, *n)),
                    sine: bvec_dot(&bvec_cross(&n_plus, &bvec_const(*n))?, along)?,
                    up: Vec::new(),
                    down: vec![normal.clone(), tangent.clone()],
                    tangent,
                    normals: vec![normal],
                    along: (
                        along.clone(),
                        Along::beside_a_plane(normal_of(0, &n_plus), *n, *plane_plus),
                    ),
                },
            })
        };
        let unformed = || crate::dihedral_side::unread(ContactRead::Crossing, band);
        let forms = formed(&leaves).ok_or_else(unformed)?;
        let signed = |sine: &Bern<T>| {
            if flip {
                sine.scaled(-T::one())
            } else {
                sine.clone()
            }
        };
        // Beside a corner each angle is read off the walls' directions clear
        // of it. What asks whether a wall has a direction, and where
        // ([`Regular`], [`Directions`]), reads them as they are.
        let corners: Vec<[bool; 2]> = (0..rows.len())
            .map(|k| rows[k].corners_of(k + 1, &stretch))
            .collect();
        let cleared = if corners.concat().contains(&true) {
            let clear = |k: usize| clear_of_corners(leaves(k), corners[k]);
            Some(formed(&clear).ok_or_else(unformed)?)
        } else {
            None
        };
        // The edge's curve has a direction on the stretch, and each wall
        // leaves it, each over its own two rows' weights there.
        let bends: Vec<T> = stretch
            .parts
            .iter()
            .filter_map(|part| part.bend)
            .flat_map(|bend| bend.0)
            .collect();
        let regular = Regular::about(
            (
                &forms.tangent,
                on_edge.point.1.hull().1.powi(on_edge.over),
                on_edge.edges,
            ),
            &forms.normals.iter().zip(&products).collect::<Vec<_>>(),
            &bends,
            band,
        );
        // The cosine is of the faces' own normals, as the sine is, and which
        // of the two is the plus face does not turn it.
        let turned = match &partner {
            Partner::Row(_) => flip,
            Partner::Plane { .. } => plus.row.flips,
        };
        let read = cleared.as_ref().unwrap_or(&forms);
        let facing = read.facing.as_ref().map(|form| Facing {
            form: if turned {
                form.scaled(-T::one())
            } else {
                form.clone()
            },
            squares: read.normals.clone(),
        });
        let run_of = |(k, row): (usize, &&PosedRow<T>)| -> Option<WallRun<T>> {
            let rows = row.others.iter().map(|spans| {
                let (off, weight) = &spans[stretch.parts[k + 1].span];
                let square = bvec_cross(along, &stretch.restrict_vec(k + 1, off))?;
                Some((bvec_dot(&square, &square)?, stretch.restrict(k + 1, weight)))
            });
            Some(WallRun {
                rows: rows.collect::<Option<_>>()?,
                weight: stretch.restrict(k + 1, &row.weights[stretch.parts[k + 1].span]),
                tangent: forms.tangent.clone(),
            })
        };
        let runs = rows.iter().enumerate().map(run_of).collect::<Option<_>>();
        let runs = runs.ok_or_else(|| crate::dihedral_side::unread(ContactRead::Crossing, band))?;
        let origin = u32::try_from(index).unwrap_or(u32::MAX);
        let (sine, norms) = (signed(&read.sine), (read.up.clone(), read.down.clone()));
        let (tangent, normals) = forms.along;
        let directions = Directions {
            sine: signed(&forms.sine),
            tangent,
            normals,
        };
        pieces.push(Piece {
            open: stretch.open,
            facing,
            directions: Some(Rc::new(directions)),
            runs,
            ..Piece::first(origin, map, sine, norms, regular)
        });
    }
    Ok(pieces)
}

// ---------------------------------------------------------------------
// The reader
// ---------------------------------------------------------------------

/// A spline face's chart with its certified image of the edge: that the
/// face holds the edge's curve within the band, at the edge's own
/// parameter, is what the reading of its row stands on.
type Wall<'a, T> = (&'a geom::NurbsSurface<T>, HeldImage<'a, T>);

/// **The image that a certificate holds of an edge on a face's chart**, on
/// the carrier's own parameter.
#[derive(Clone, Copy)]
pub(crate) struct HeldImage<'a, T: Real>(&'a crate::Pcurve<T>);

impl<'a, T: Real> HeldImage<'a, T> {
    /// The image that `row` certifies.
    pub(crate) fn of(row: &'a crate::pcurve_cache::PcurveCache<T>) -> Self {
        Self(row.pcurve())
    }

    /// `row`'s image read off its value channel, where its certificate is
    /// decided; `None` where the image has none.
    pub(crate) fn values(
        row: &crate::pcurve_cache::PcurveCache<T>,
    ) -> Option<crate::Pcurve<T::Value>> {
        geom_core::scalar_map::MapScalar::projected(row.pcurve())
    }

    /// The image `values` of a row's own value channel ([`Self::values`]).
    pub(crate) const fn on_values(values: &'a crate::Pcurve<T>) -> Self {
        Self(values)
    }

    /// Whether a face holds the edge as an arc rim of its chart.
    fn is_arc_rim(self) -> bool {
        matches!(self.0, crate::Pcurve::IsoArc { .. })
    }
}

/// A spline face as a [`Wall`], where it has an image.
fn wall<'a, T: Real>(face: &'a Surface<T>, image: Option<HeldImage<'a, T>>) -> Option<Wall<'a, T>> {
    Some((face.spline_chart()?, image?))
}

/// [`contact_held`] of two faces on their certified rows.
pub(crate) fn contact_over<T: Decide>(
    faces: [(&Surface<T>, Option<&crate::pcurve_cache::PcurveCache<T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arms: ContactArms<T>,
    band: Band,
) -> Option<Result<Contact<T>, Indeterminate>> {
    let faces = faces.map(|(face, row)| (face, row.map(HeldImage::of)));
    contact_held(faces, carrier, span, arms, band)
}

/// **The contact of two faces along `carrier` over `span`, by whichever
/// identity means the geometry admits** (module docs): two analytic faces
/// along a line, a conic or a spline carrier, two spline faces each
/// holding the edge as a row of its chart, or a spline face holding it as
/// a row against a plane. `None` where none reaches the edge, whatever its
/// class: there a crease is carried by the turn bound and a tangency is not
/// read.
///
/// A row is read only along a certified image, which its reading stands on
/// ([`Wall`]).
///
/// Two means also answer `None` where they decide nothing, so the turn
/// bound still carries what it can: a spline carrier's, and an arc row's.
/// An edge of a screw's wall is read off its section ([`crate::screw_contact`]).
/// A spline carrier between two analytic faces is a fit, on them within
/// its tolerance and not by construction, so a touch along one is no
/// proof (C7) and is `None` too: only its crossings are read. **Two planes,
/// and one surface on both sides, are the exceptions**: two planes' normals
/// are the same at every point, and a surface touches itself at each of
/// its own, so the touch owes nothing to where the fit runs, and stands. A
/// surface is one where both faces hold one record, whatever it is boxed by, or
/// by its stored values, each a point. That one asks nothing
/// of the carrier, so it is the answer along a spiric or a periodic spline
/// too, which no form is written along ([`carrier_pieces`]), where the surface
/// is one sheet with a normal everywhere ([`one_sheet`]). A reading
/// not taken leaves nothing on the record: the turn bound's stands alone.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: a spline carrier's or an arc row's reading that is not taken leaves nothing on the record (ledger row F84), neither an escalation nor a touch decided and not used, and the turn bound is read in its place; one that is taken is spliced whole"
)]
pub(crate) fn contact_held<T: Decide>(
    faces: EdgeFaces<'_, T>,
    carrier: &Curve3<T>,
    span: (T, T),
    arms: ContactArms<T>,
    band: Band,
) -> Option<Result<Contact<T>, Indeterminate>> {
    if let Some(read) = crate::screw_contact::contact(
        faces.map(|(s, image)| (s, image.map(|held| held.0))),
        arms,
        band,
    ) {
        return Some(read);
    }
    let fitted =
        matches!(carrier, Curve3::Nurbs(_)) && conic_reaches([faces[0].0, faces[1].0], carrier);
    let [(plus, _), (minus, _)] = faces;
    let planes = matches!(
        (plus, minus),
        (Surface::Plane { .. }, Surface::Plane { .. })
    );
    // One value, and a point: two boxes alike may hold two surfaces.
    let one = |x: T, y: T| x.same_value(y) && (x - y).same_value(T::zero());
    let own = core::ptr::eq(plus, minus) || plus.shares_content_by(minus, one);
    if own && one_sheet(plus) && matches!(carrier, Curve3::Spiric { .. } | Curve3::Periodic(_)) {
        return Some(Ok(Contact::Touching));
    }
    let anywhere = planes || own;
    let arc = faces
        .iter()
        .any(|&(_, image)| image.is_some_and(HeldImage::is_arc_rim));
    let read = || {
        let (cover, analytic) = identity_pieces(faces, carrier, span, Asked::Contact, band)?;
        Some(cover.and_then(|cover| decide_cover(cover, arms, analytic, band)))
    };
    if !(fitted || arc) {
        return read();
    }
    let read = geom_core::k_stats::sealed(read);
    let answers = match read.look() {
        None | Some(Err(_)) => false,
        Some(Ok(Contact::Touching)) => !fitted || anywhere,
        Some(Ok(Contact::Crossing(_) | Contact::Crossings | Contact::Mixed { .. })) => true,
    };
    if answers {
        read.splice()
    } else {
        let _not_taken = read.dropped_under("F84");
        None
    }
}

/// The two faces, each with its certified image of the edge where it has one.
pub(crate) type EdgeFaces<'a, T> = [(&'a Surface<T>, Option<HeldImage<'a, T>>); 2];

/// What a cover is formed to read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Asked {
    /// The contact, off the sine alone.
    Contact,
    /// And how the faces lie ([`Piece::facing`]).
    Facing,
}

/// A cover, or why it is not formed, with the analytic faces it lies
/// between.
type Cover<'a, T> = (
    Result<Vec<Piece<T>>, Indeterminate>,
    Option<AlongFaces<'a, T>>,
);

/// Whether a surface is one smooth sheet: it passes no point twice and has a
/// normal at each, so its two sides along any curve in it are one piece of it.
/// A torus's radii are decided a ring's where it is minted. A cone and a
/// spindle have an apex, and a spline may fold or cross itself.
fn one_sheet<T: Real>(surface: &Surface<T>) -> bool {
    match surface {
        Surface::Plane { .. }
        | Surface::Sphere { .. }
        | Surface::Spheroid { .. }
        | Surface::Cylinder { .. }
        | Surface::EllipticCylinder { .. }
        | Surface::Torus { .. } => true,
        Surface::Cone(_) | Surface::Spindle { .. } | Surface::Nurbs(_) | Surface::Approx(_) => {
            false
        }
    }
}

/// [`contact_held`]'s identity means, each its cover of the edge.
fn identity_pieces<'a, T: Decide>(
    faces: EdgeFaces<'a, T>,
    carrier: &'a Curve3<T>,
    span: (T, T),
    asked: Asked,
    band: Band,
) -> Option<Cover<'a, T>> {
    let [(plus, _), (minus, _)] = faces;
    if conic_reaches([plus, minus], carrier) {
        let cover = conic_first_cut([plus, minus], carrier, span, asked, band)?;
        let faces = AlongFaces {
            faces: [plus, minus],
            carrier,
            span,
        };
        return Some((cover, Some(faces)));
    }
    Some((row_pieces(faces, carrier, span, asked, band)?, None))
}

/// Which way two faces that touch along an edge leave it ([`sides_along`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Leaving {
    /// Their charts' normals about the edge point one way (`Positive`) or
    /// opposite ways, over the whole edge.
    OneWay(NonzeroSign),
    /// One way on one side of a stretch of the edge, and the other way on the
    /// other: a face turns over inside it.
    Turns {
        /// Where the stretch starts.
        from: CoverPoint,
        /// Where it ends.
        to: CoverPoint,
    },
}

/// **Which way two faces that touch along an edge leave it, over the whole
/// edge**: whether their charts' normals about the edge, `N₊` and `N₋`
/// (`C′ × D`), point one way (`Positive`) or opposite ways, all along.
///
/// The contact does not say it ([`contact_held`]). A touch is a sine within the
/// band, which a wall folded back on its neighbour has too; and where an `N`
/// goes through zero and turns over, a sine that is zero throughout is a touch
/// on both sides of that place ([`Norms::magnitude`]). So the cosine is read at
/// every point, and nothing is argued from one point to another.
///
/// **It is a sign, and no size.** `N₊·N₋` scales with how fast each chart
/// leaves the edge, so each `N` is first decided off zero, as the distance from
/// the edge to its chart's next row ([`ContactRead::RowLeaves`]), and the cosine
/// then over the two lengths and levered at `arm` ([`ContactRead::RowSide`]).
/// Both are read on every piece, one that decides nothing halved. No bound is
/// off zero on a piece that holds a place where an `N` vanishes, so a wall that
/// turns over inside the edge is never read one way. **Two sides that go on
/// across the edge on one stretch and are folded on another are not one
/// edge**: they are read to turn ([`Leaving::Turns`]) where two pieces are
/// decided opposite ways, and are undecided where the part turned over is too
/// short to hold one ([`SIDE_DEPTH`]).
///
/// **At an end of the edge an `N` may vanish**, as at a pole or an apex, where
/// a chart comes to a point. There it is `x` or `x²` times a form that does
/// not ([`Sides::first`]), and that form is read in its place: it has `N`'s
/// direction everywhere but at the vertex, up to the coefficient that is taken
/// for zero there. That one moves the chart's next row by less than the band,
/// and so can turn it over where it lies within the band of the edge. **So a
/// turn that the form shows is one only where `N` shows it too**, at a point
/// on either side of it where the chart is farther from the edge than the band
/// ([`Sides::shown`]), and is undecided where `N` does not. An end where an
/// `N` vanishes to a higher order is undecided.
///
/// `None` where neither face is a spline chart whose row the edge is
/// ([`row_pieces`]). An analytic face's normal vanishes nowhere along an edge
/// that keeps clear of a cone's apex, so two that touch all along leave it the
/// way they do at any one point.
///
/// # Errors
///
/// The first decision left open, or a bound on the work.
pub(crate) fn sides_along<T: Decide>(
    faces: [(&Surface<T>, Option<HeldImage<'_, T>>); 2],
    carrier: &Curve3<T>,
    span: (T, T),
    arm: Lever<T>,
    band: Band,
) -> Option<Result<Leaving, Indeterminate>> {
    let [(plus, _), (minus, _)] = faces;
    if conic_reaches([plus, minus], carrier) {
        return None;
    }
    let cover = row_pieces(faces, carrier, span, Asked::Contact, band)?;
    Some(cover.and_then(|cover| {
        let last = cover.iter().map(|p| p.origin).max();
        let first = cover
            .iter()
            .map(|p| Sides::first(p, [p.origin == 0, Some(p.origin) == last], band))
            .collect::<Result<Vec<_>, _>>()?;
        decide_side(first, arm, band)
    }))
}

/// How far a chart's next row lies from the edge at least, and the cosine's bounds from
/// below, as it is and negated ([`Sides::bounds`]).
type SideBounds<T> = (T, [T; 2]);

/// Which way two faces leave their edge, over one piece of its cover
/// ([`sides_along`]).
struct Sides<T> {
    /// Where it lies in the cover.
    from: CoverPoint,
    /// Whether the edge is known to hold it ([`Piece::open`]): one it may not
    /// hold shows no turn.
    held: bool,
    /// `|C′|²`.
    run: Bern<T>,
    /// Each face's normal about the edge and what it is over ([`Along::Chart`]),
    /// nothing for a plane's, which is a unit vector.
    normals: [(BVec<T>, Option<Bern<T>>); 2],
    /// The whole first cut with nothing divided out, where something was.
    undivided: Option<Rc<Self>>,
}

impl<T: Decide> Sides<T> {
    /// A first cut's, each chart's normal divided at an end of the edge
    /// (`at`) by the order it vanishes to there, [`END_ORDERS`] at most: in Bernstein form
    /// `x·Bᵢⁿ⁻¹(x) = (i + 1)/n · Bᵢ₊₁ⁿ(x)`, so the quotient's coefficients are
    /// the form's own, but the one at the end, each over that factor.
    ///
    /// **What a division leaves out is the coefficient at the end**, and it is
    /// taken for zero where the most that it takes the chart from the edge,
    /// anywhere on the piece, is less than the band: over the least weights and
    /// the least speed. That holds its distance at the end itself, and also where
    /// the edge runs slower or a weight is less than there. Over the greatest
    /// of them it would be less than the distance, and a chart that leaves the
    /// edge the wrong way beside the end could be taken to vanish there.
    ///
    /// # Errors
    ///
    /// Whether a normal vanishes at the end is in the band or has no value,
    /// as where the edge has no speed there, or a direction the piece's sine is
    /// read between is not decided ([`Regular`]).
    fn first(piece: &Piece<T>, at: [bool; 2], band: Band) -> Result<Self, Indeterminate> {
        if let Regular::Undecided(cause) = piece.regular {
            return Err(cause);
        }
        let unread = || crate::dihedral_side::unread(ContactRead::RowSide, band);
        let directions = piece.directions.as_deref().ok_or_else(unread)?;
        let run = bvec_dot(&directions.tangent, &directions.tangent).ok_or_else(unread)?;
        let slowest = run.hull().0.max(T::zero());
        let whole = |normal: &Along<T>| match normal {
            Along::Plane(n) => (n.map(Bern::constant), None),
            Along::Chart {
                normal,
                distance_weights,
                ..
            } => (normal.clone(), Some(distance_weights.clone())),
        };
        let mut orders = 0;
        let mut divided = |normal: &Along<T>| {
            let (mut normal, weight) = whole(normal);
            let Some(weight) = weight else {
                return Ok((normal, None));
            };
            for end in [End::Start, End::Finish] {
                let held = match end {
                    End::Start => at[0],
                    End::Finish => at[1],
                };
                if !held {
                    continue;
                }
                for _ in 0..END_ORDERS {
                    let n = normal[0]
                        .degree()
                        .min(normal[1].degree())
                        .min(normal[2].degree());
                    let there = normal.each_ref().map(|c| match end {
                        End::Start => c.0[0],
                        End::Finish => c.0[c.degree()],
                    });
                    let far = (Vec3::new(there[0], there[1], there[2]).norm_squared() / slowest)
                        .sqrt()
                        / weight.hull().0;
                    let vanishes = crate::dihedral::decide_magnitude(
                        ContactRead::RowLeaves,
                        Margin::of(far).hull_bound(),
                        band,
                    )
                    .map_err(Escalation::erased)?;
                    if n == 0 || vanishes == Magnitude::Positive {
                        break;
                    }
                    normal = normal.each_ref().map(|c| c.over_end(end));
                    orders += 1;
                }
            }
            Ok((normal, Some(weight)))
        };
        let [plus, minus] = &directions.normals;
        let normals = [divided(plus)?, divided(minus)?];
        let as_it_is = Self {
            from: piece.start(),
            held: piece.open.is_none(),
            normals: directions.normals.each_ref().map(whole),
            run,
            undivided: None,
        };
        if orders == 0 {
            return Ok(as_it_is);
        }
        Ok(Self {
            from: as_it_is.from,
            held: as_it_is.held,
            normals,
            run: as_it_is.run.clone(),
            undivided: Some(Rc::new(as_it_is)),
        })
    }

    /// What shows that the charts themselves leave the edge as a decided piece
    /// reads: its own bounds, or where an end's zero is divided out of it, which
    /// may turn it over within the band, those of the charts at its two ends and
    /// its middle, each a point's.
    fn shown(&self) -> Vec<SideBounds<T>> {
        let Some(whole) = &self.undivided else {
            return self.bounds().into_iter().collect();
        };
        let CoverPoint { num, depth, .. } = self.from;
        let parts = T::integer(2).powi(i32::from(depth) + 1);
        [0, 1, 2]
            .into_iter()
            .filter_map(|k| {
                let x = T::integer(2 * num + k) / parts;
                let there = |of: &Bern<T>| Bern::constant(of.at(x));
                Self {
                    from: self.from,
                    held: self.held,
                    run: there(&whole.run),
                    normals: whole.normals.each_ref().map(|(normal, weight)| {
                        (normal.each_ref().map(there), weight.as_ref().map(there))
                    }),
                    undivided: None,
                }
                .bounds()
            })
            .collect()
    }

    fn halves(&self) -> [Self; 2] {
        let (r0, r1) = self.run.halves();
        let split = |(normal, weight): &(BVec<T>, Option<Bern<T>>)| {
            let [(x0, x1), (y0, y1), (z0, z1)] = normal.each_ref().map(Bern::halves);
            let (w0, w1) = weight.as_ref().map(Bern::halves).unzip();
            (([x0, y0, z0], w0), ([x1, y1, z1], w1))
        };
        let [(p0, p1), (m0, m1)] = self.normals.each_ref().map(split);
        let [first, second] = self.from.halves();
        [
            Self {
                from: first,
                held: self.held,
                run: r0,
                normals: [p0, m0],
                undivided: self.undivided.clone(),
            },
            Self {
                from: second,
                held: self.held,
                run: r1,
                normals: [p1, m1],
                undivided: self.undivided.clone(),
            },
        ]
    }

    /// The least that a chart's next row lies from the edge over the piece, and the
    /// cosine's bounds from below, as it is and negated. `None` past the degree
    /// a product is exact at.
    fn bounds(&self) -> Option<SideBounds<T>> {
        let [plus, minus] = &self.normals;
        let dot = bvec_dot(&plus.0, &minus.0)?.hull();
        let along = self.run.hull().1;
        let mut leaves: Option<T> = None;
        let mut most = T::one();
        for (normal, weight) in [plus, minus] {
            let (least, greatest) = bvec_dot(normal, normal)?.hull();
            most = most * greatest;
            if let Some(weight) = weight {
                let far = (least.max(T::zero()) / along).sqrt() / weight.hull().1;
                leaves = Some(leaves.map_or(far, |l| l.min(far)));
            }
        }
        let most = most.sqrt();
        Some((leaves?, [dot.0 / most, -dot.1 / most]))
    }
}

/// [`sides_along`] over the first cuts `pieces`, each that decides nothing
/// halved up to [`SIDE_DEPTH`] times ([`in_rounds`]), within [`READS`] reads of halves.
/// The first cut is the walls' own knots, and there may be more of them than
/// `READS`, so they are not counted. A wall with a fold in each of many
/// spans may spend it, and is undecided.
///
/// # Errors
///
/// The escalation of the first piece left undecided, where no two decided ones
/// disagree; and unread where two do and the charts do not show it
/// ([`Sides::shown`]).
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, dropped: each piece, and each point that may show its turn, is explored aside, and the verdict's own decisions are taken again in the caller's frame: the least over every piece, the two that show a turn, or the first left undecided"
)]
fn decide_side<T: Decide>(
    pieces: Vec<Sides<T>>,
    arm: Lever<T>,
    band: Band,
) -> Result<Leaving, Indeterminate> {
    let unread = || crate::dihedral_side::unread(ContactRead::RowSide, band);
    let reading = |piece: &Sides<T>| {
        let Some(bounds) = piece.bounds() else {
            return (None, false);
        };
        let got = geom_core::k_stats::sealed(|| side_of(bounds, arm, band))
            .dropped_under("F86")
            .ok();
        let again = got.is_none() && piece.from.depth < SIDE_DEPTH;
        (Some((bounds, got)), again)
    };
    let read = in_rounds(
        pieces,
        READS,
        reading,
        |_| false,
        |piece, _| piece.halves(),
        |piece| piece.from,
    )
    .into_iter()
    .map(|(piece, got)| got.map(|(bounds, got)| (piece, bounds, got)))
    .collect::<Option<Vec<_>>>()
    .ok_or_else(unread)?;
    let decided = || {
        read.iter()
            .filter(|(piece, ..)| piece.held)
            .filter_map(|(piece, _, got)| Some((piece, (*got)?)))
    };
    let mut ways = decided().map(|(_, way)| way);
    let first_way = ways.next();
    if ways.any(|way| Some(way) != first_way) {
        // A turn is one between two places that the charts themselves show.
        let shown: Vec<_> = decided()
            .filter_map(|(piece, way)| {
                let bounds = piece.shown().into_iter().find(|&bounds| {
                    let there = geom_core::k_stats::sealed(|| side_of(bounds, arm, band));
                    there.dropped_under("F86") == Ok(way)
                })?;
                Some((piece.from, bounds, way))
            })
            .collect();
        let turn = shown.array_windows().find(|[a, b]| a.2 != b.2);
        let [a, b] = turn.ok_or_else(unread)?;
        let _shown = [a, b].map(|(_, bounds, _)| side_of(*bounds, arm, band));
        return Ok(Leaving::Turns {
            from: CoverPoint {
                num: a.0.num + 1,
                ..a.0
            },
            to: b.0,
        });
    }
    let whole = match read.iter().find(|(.., got)| got.is_none()) {
        Some(&(_, bounds, _)) => bounds,
        None => read
            .iter()
            .map(|&(_, bounds, _)| bounds)
            .reduce(|(l, [p, n]), (m, [q, o])| (l.min(m), [p.min(q), n.min(o)]))
            .ok_or_else(unread)?,
    };
    side_of(whole, arm, band).map(Leaving::OneWay)
}

/// The way the faces leave over what `bounds` bound: every chart off the edge,
/// and then the cosine of one sign.
///
/// # Errors
///
/// The question's one escalation.
fn side_of<T: Decide>(
    (leaves, [positive, negative]): SideBounds<T>,
    arm: Lever<T>,
    band: Band,
) -> Result<NonzeroSign, Indeterminate> {
    use geom_core::k_stats::{AttemptEnd, Ended, Unanswered};
    let past = |name, length: Held<T>| {
        geom_core::k_stats::decide_passing(
            name,
            Margin::held(length).hull_bound().lower_bound(),
            band,
            geom_core::SizedPass::Positive,
        )
        .map(|read| read.sign == Sign::Positive)
        .map_err(Escalation::erased)
    };
    let attempts = [(positive, Sign::Positive), (negative, Sign::Negative)];
    let read =
        geom_core::k_stats::read_in_turn(ContactRead::RowSide, attempts, |(cosine, sign)| {
            let ended = |ending| Err(Ended { ending, report: () });
            let read = past(ContactRead::RowLeaves, Held::read(leaves)).and_then(|leaves| {
                let cosine = Held::read(cosine) * arm.held_read().length();
                Ok(leaves && past(ContactRead::RowSide, cosine)?)
            });
            Ok::<_, core::convert::Infallible>(match read {
                Ok(true) => Ok(sign),
                Ok(false) => ended(AttemptEnd::Unread),
                Err(open) => ended(open.into()),
            })
        });
    let Ok(read) = read;
    match read {
        Ok(Sign::Positive) => Ok(NonzeroSign::Positive),
        Ok(Sign::Negative) => Ok(NonzeroSign::Negative),
        Ok(Sign::Zero) => unreachable!("an attempt answers the nonzero sign it asked"),
        Err(Unanswered::Escalated { escalation, .. }) => Err(escalation),
        Err(Unanswered::Unrecorded { .. }) => {
            Err(crate::dihedral_side::unread(ContactRead::RowSide, band))
        }
    }
}

/// A spline face's row against the other face's or against a plane, in the
/// pieces it is first cut into ([`net_cover`], [`plane_cover`]); `None` where
/// neither reaches the edge.
fn row_pieces<T: Decide>(
    [(plus, image_plus), (minus, image_minus)]: EdgeFaces<'_, T>,
    carrier: &Curve3<T>,
    span: (T, T),
    asked: Asked,
    band: Band,
) -> Option<Result<Vec<Piece<T>>, Indeterminate>> {
    let plane = |face: &Surface<T>| match face {
        Surface::Plane { frame, .. } => Some((frame.axis(), frame.origin())),
        _ => None,
    };
    match (plane(plus), plane(minus)) {
        (None, Some(plane)) => {
            let wall = wall(plus, image_plus)?;
            plane_cover(wall, plane, false, carrier, span, asked, band)
        }
        (Some(plane), None) => {
            let wall = wall(minus, image_minus)?;
            plane_cover(wall, plane, true, carrier, span, asked, band)
        }
        _ => {
            let walls = [wall(plus, image_plus)?, wall(minus, image_minus)?];
            net_cover(walls, carrier, span, asked, band)
        }
    }
}

#[cfg(test)]
mod two_walls_rows;

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use super::fold::{Ends, Folded, opens_from_ends};
    use super::*;
    use crate::pcurve_cache::projected::{Locus, Meters};
    use core::fmt::Debug;
    use geom_core::canonical_form::CanonicalSurface;
    use geom_core::{Interval, Point3, Tol};

    // Marked here too: the gates read a file as test code by its own `mod`.
    #[cfg(test)]
    mod arc_rim_rows;
    #[cfg(test)]
    mod sides_rows;
    #[cfg(test)]
    mod two_copies_rows;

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
        Surface::Cone(geom::Cone::at_apex(
            frame(apex, [0.0, 0.0, 1.0]),
            geom::ConeSlope::fixture_half_angle(c(half)),
        ))
    }

    fn torus<T: Decide>(o: [f64; 3], major: f64, minor: f64) -> Surface<T> {
        Surface::Torus {
            frame: frame(o, [0.0, 0.0, 1.0]),
            ring: geom::RingTorus::fixture(c(major), c(minor), Tol::witness()),
        }
    }

    fn line<T: Decide>(o: [f64; 3], dir: [f64; 3]) -> Curve3<T> {
        Curve3::line(p(o), geom_core::UnitVec3::along(v(dir)))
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

    fn crossing<T: Real>(got: &Result<Contact<T>, Indeterminate>) -> bool {
        matches!(got, Ok(Contact::Crossing(_)))
    }

    fn touching<T: Real>(got: &Result<Contact<T>, Indeterminate>) -> bool {
        matches!(got, Ok(Contact::Touching))
    }

    /// **One smooth sheet on both sides of a spiric or a periodic edge
    /// touches itself, and nothing else is said along either**: a torus of
    /// other radii is another surface, however near, a cone and a spindle have an
    /// apex, and a spline net can cross itself, as this one does along a line,
    /// and so can a fit on it: one of those twice may be two sheets that cross
    /// there. One record boxed is one surface, and two boxes alike are not. Red where the carrier's having no form leaves the first
    /// unread, or where one key's worth of values is enough for any surface.
    #[test]
    fn one_sheet_on_both_sides_touches_along_an_edge_with_no_form() {
        let own = torus::<f64>([0.0; 3], 2.0, 1.0);
        let near = torus([0.0; 3], 2.0, 1.0 + 1e-15);
        let (cone, spindle) = (cone([0.0; 3], 0.5), lemon());
        // A loop along `u`, straight along `v`.
        let round = |z: f64| [[0.0, 0.0, z], [3.0, 2.0, z], [-2.0, 2.0, z], [1.0, 0.0, z]];
        let crossed = wall_of::<f64>(&[&round(0.0), &round(1.0)]);
        let Surface::Nurbs(net) = &crossed else {
            unreachable!("a net")
        };
        let whole = (0.0, 1.0);
        let fit = Surface::Approx(std::sync::Arc::new(geom::ApproxSurface::new(
            geom::SurfaceSpec {
                description: geom::SurfaceDescription::Offset {
                    base: net.clone(),
                    d: 0.25,
                },
                fit: (**net).clone(),
                window: geom::ApproxWindow { u: whole, v: whole },
            },
        )));
        let spiric = Curve3::Spiric {
            frame: frame([0.0; 3], [0.0, 0.0, 1.0]),
            ring: geom::RingTorus::fixture(2.0, 1.0, Tol::witness()),
            offset: 0.5,
        };
        let round = [0.0, 1.0, 2.0, 3.0, 4.0, 5.0].map(|t: f64| {
            let (s, c) = t.sin_cos();
            Point3::new(2.0 * c, 2.0 * s, 1.0)
        });
        let round = geom::PeriodicNurbs3::interpolate(&round).unwrap();
        let periodic = Curve3::Periodic(std::sync::Arc::new(round));
        let read = |faces: [&Surface<f64>; 2], carrier: &Curve3<f64>| {
            let arm = geom_core::test_support::fixture_lever(1.0);
            let arms = ContactArms {
                crossing: LazyArm::known(arm),
                touching: crate::ReachBounds::exact(arm),
            };
            let faces = faces.map(|face| (face, None));
            contact_held(faces, carrier, (0.1, 0.4), arms, band())
        };
        for carrier in [&spiric, &periodic] {
            let got = read([&own, &own.clone()], carrier);
            assert!(matches!(got, Some(Ok(Contact::Touching))), "{got:?}");
            for (what, faces) in [
                ("another torus", [&own, &near]),
                ("a cone", [&cone, &cone]),
                ("a spindle", [&spindle, &spindle]),
                ("a net that crosses itself", [&crossed, &crossed]),
                ("a fit on it", [&fit, &fit]),
            ] {
                assert!(read(faces, carrier).is_none(), "{what}");
            }
        }
        let boxed = Surface::Torus {
            frame: frame([0.0; 3], [0.0, 0.0, 1.0]),
            ring: geom::RingTorus::fixture(
                Interval::from_bounds(2.0, 2.001),
                c(1.0),
                Tol::witness(),
            ),
        };
        let carrier = Curve3::Spiric {
            frame: frame([0.0; 3], [0.0, 0.0, 1.0]),
            ring: geom::RingTorus::fixture(c(2.0), c(1.0), Tol::witness()),
            offset: c(0.5),
        };
        let read = |faces: [&Surface<Interval>; 2]| {
            let arm = geom_core::test_support::fixture_lever(c(1.0));
            let arms = ContactArms {
                crossing: LazyArm::known(arm),
                touching: crate::ReachBounds::exact(arm),
            };
            let faces = faces.map(|face| (face, None));
            contact_held(faces, &carrier, (c(0.1), c(0.4)), arms, band())
        };
        assert!(matches!(
            read([&boxed, &boxed]),
            Some(Ok(Contact::Touching))
        ));
        assert!(read([&boxed, &boxed.clone()]).is_none());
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

    /// **An elliptic wall's class along a ruling and round its section**: it
    /// touches itself (its own seam) and its tangent plane along a ruling
    /// at any place round it, crosses a plane leaned off that one, and
    /// crosses a plane square to it round the whole section, at both
    /// scalars.
    ///
    /// Mutant: the radial part taken for the normal, a circular cylinder's,
    /// which leans off the tangent plane away from the vertices.
    #[test]
    fn an_elliptic_wall_reads_its_class_by_its_own_normal() {
        fn cases<T: Decide + Debug>() {
            let (a, b) = (2.0, 0.75);
            let f = frame::<f64>([0.0; 3], [0.0, 0.0, 1.0]);
            let wall = Surface::<T>::EllipticCylinder {
                frame: frame([0.0; 3], [0.0, 0.0, 1.0]),
                section: geom::SectionAxes::fixture_at(a, b, Tol::witness()),
            };
            for u in [0.0, 0.7, 1.4, 2.9, 5.0] {
                let (s, k) = f64::sin_cos(u);
                let at = (f.u_ref() * (a * k) + f.v_ref() * (b * s)).to_array();
                let n = (f.u_ref() * (b * k) + f.v_ref() * (a * s)).normalize();
                let ruling = line::<T>(at, [0.0, 0.0, 1.0]);
                let tangent = plane::<T>(at, n.to_array());
                let leaned = (n + f.axis().cross(n) * 0.2).normalize();
                let leaned = plane::<T>(at, leaned.to_array());
                let class = |other: &Surface<T>| read([&wall, other], &ruling, (-1.0, 1.0));
                assert!(touching(&class(&wall)), "its own seam at {u}");
                assert!(touching(&class(&tangent)), "its tangent plane at {u}");
                assert!(crossing(&class(&leaned)), "a leaned plane at {u}");
            }
            let section = Curve3::Ellipse(geom::Ellipse::new(
                frame([0.0; 3], [0.0, 0.0, 1.0]),
                geom_core::Size::fixture(c(a)),
                geom_core::Size::fixture(c(b)),
            ));
            let cap = plane([0.0; 3], [0.0, 0.0, 1.0]);
            assert!(
                crossing(&read([&wall, &cap], &section, (0.1, 6.1))),
                "a cap"
            );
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
            let Ok(Contact::Mixed { from, to }) = got else {
                panic!("a turn through the touch: {got:?}");
            };
            // Where a point of the cover is on the carrier.
            let past = (c(0.3), c(core::f64::consts::PI - 0.3));
            let cut = conic_first_cut([&a, &b], &ellipse, past, Asked::Contact, band());
            let cut = cut.unwrap().unwrap();
            let param = |at: CoverPoint| {
                let mut piece = cut[usize::try_from(at.piece).unwrap()].clone();
                piece.depth = at.depth;
                piece.param(at.num)
            };
            let params = (param(from), param(to));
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

    /// Arms of 1 below and `above` above, as a cell reads them.
    struct Above<T: Real>(Lever<T>);

    impl<T: Real> crate::ReadAbove<T> for Above<T> {
        fn above(&self) -> Option<Lever<T>> {
            Some(self.0)
        }
    }

    fn above<T: Decide>(length: f64) -> Above<T> {
        Above(geom_core::test_support::fixture_lever(c(length)))
    }

    /// `forms` in units of ε.
    fn scaled<T: Decide>(forms: &[&[f64]]) -> Vec<Bern<T>> {
        let e = band().zero();
        let form = |form: &&[f64]| Bern::of(form.iter().map(|b| c(b * e)));
        forms.iter().map(form).collect()
    }

    /// `forms` as a cover's pieces, one over each unit of the parameter,
    /// between unit normals.
    fn cover_of<T: Decide>(forms: &[Bern<T>]) -> Vec<Piece<T>> {
        let one = || vec![Bern::constant(T::one())];
        let piece = |(k, form): (u32, &Bern<T>)| {
            let from = c::<T>(f64::from(k));
            Piece::first(
                k,
                ParamMap::Affine(from, from + T::one()),
                form.clone(),
                (one(), one()),
                Regular::ByConstruction,
            )
        };
        (0..).zip(forms).map(piece).collect()
    }

    /// The contact over [`cover_of`] `forms`, at the arms `arms`.
    fn stated_over<T: Decide>(
        forms: &[Bern<T>],
        arms: ContactArms<'_, T>,
    ) -> Result<Contact<T>, Indeterminate> {
        decide_cover(cover_of(forms), arms, None, band())
    }

    fn stated<T: Decide>(forms: &[Bern<T>]) -> Result<Contact<T>, Indeterminate> {
        stated_over(forms, unit_arms())
    }

    /// The sign, or the class, a cover reads, and what it records.
    type Said = (&'static str, Vec<(geom_core::Predicate, Sign)>);

    /// What `stated` says of `forms`. An undecided contact records an
    /// escalation, and no other does.
    fn said_by<T: Decide + Debug>(forms: &[Bern<T>]) -> Said {
        said_over(cover_of(forms))
    }

    /// [`said_by`] a cover.
    fn said_over<T: Decide + Debug>(cover: Vec<Piece<T>>) -> Said {
        let bracket = geom_core::k_stats::Bracket::open();
        let got = decide_cover(cover, unit_arms(), None, band());
        let log = bracket.finish();
        let class = match &got {
            Ok(Contact::Crossing(k)) if k.sign == NonzeroSign::Positive => "positive",
            Ok(Contact::Crossing(_)) => "negative",
            Ok(Contact::Touching) => "touch",
            Ok(Contact::Crossings) => "crossings",
            Ok(Contact::Mixed { .. }) => "mixed",
            Err(_) => "undecided",
        };
        assert_eq!(
            got.is_err(),
            !log.escalations.is_empty(),
            "{got:?}: {log:?}"
        );
        let verdicts = log.verdicts.iter().map(|v| (v.predicate, v.sign));
        (class, verdicts.collect())
    }

    /// A quadratic of `2³⁰·ε` over the square of the distance from `at`, less
    /// `depth·ε`.
    fn dip_at(at: f64, depth: f64) -> [f64; 3] {
        let a = 2.0_f64.powi(30);
        [
            a * at * at - depth,
            -a * at * (1.0 - at) - depth,
            a * (1.0 - at) * (1.0 - at) - depth,
        ]
    }

    /// **The rows of the rule**: forms in units of ε, at an arm of 1 where a
    /// margin past 10 is decided, and the class of the edge.
    fn two_lengths_rows() -> Vec<(&'static str, Vec<f64>, &'static str)> {
        vec![
            ("closing at its first order", vec![0.0, 400.0], "positive"),
            ("at its second", vec![0.0, 0.0, 400.0], "positive"),
            ("at its third", vec![0.0, 0.0, 0.0, 400.0], "positive"),
            ("from 0.9 against it", vec![-0.9, 40.0], "positive"),
            ("from 0.9 toward it", vec![0.9, 40.0], "positive"),
            ("from inside the band", vec![5.0, 40.0], "positive"),
            ("from 2 against it", vec![-2.0, 40.0], "undecided"),
            ("from 20 against it", vec![-20.0, 40.0], "mixed"),
            ("never past the band", vec![0.0, 9.0], "undecided"),
            ("within ε", vec![0.9, -0.9], "touch"),
            ("a dip to zero", vec![400.0, -400.0, 400.0], "positive"),
            ("a dip 0.5 past it", vec![400.0, -401.0, 400.0], "positive"),
            ("a dip 5 past it", vec![400.0, -410.0, 400.0], "undecided"),
            ("a dip 20 past it", vec![400.0, -440.0, 400.0], "mixed"),
            ("a sign that turns", vec![-400.0, 400.0], "mixed"),
            (
                "a steep dip at a third",
                dip_at(1.0 / 3.0, 0.5).to_vec(),
                "positive",
            ),
            ("one near an end", dip_at(0.01, 0.0).to_vec(), "positive"),
            (
                "a slow start",
                vec![0.0, 1.59, 25.5, 84.6, 200.0],
                "positive",
            ),
        ]
    }

    /// **An edge is classed by two lengths of the whole of it** (C7): the
    /// most its faces part to one side and the most to the other. Each row of
    /// [`two_lengths_rows`] as it stands, mirrored, and turned over, over a
    /// point and a point box. Red where a stretch short of the band refutes a
    /// crease for where along the edge it lies, for the order it closes at,
    /// or for how long it is; where a lean past ε is conceded; and at a
    /// halving depth of 10, for the steep dip.
    #[test]
    fn an_edge_is_classed_by_two_lengths_of_the_whole_of_it() {
        fn case<T: Decide + Debug>() {
            for (what, form, class) in two_lengths_rows() {
                let mirrored: Vec<f64> = form.iter().rev().copied().collect();
                for form in [form, mirrored] {
                    let over: Vec<f64> = form.iter().map(|b| -b).collect();
                    let turned = if class == "positive" {
                        "negative"
                    } else {
                        class
                    };
                    for (form, class) in [(&form, class), (&over, turned)] {
                        let (got, _) = said_by::<T>(&scaled(&[form]));
                        assert_eq!(got, class, "{}: {what}: {form:?}", T::NAME);
                    }
                }
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// The same at the symbolic scalars.
    #[test]
    fn an_edge_is_classed_by_two_lengths_symbolically() {
        fn case<T: Decide + Debug>() {
            for (what, form, class) in two_lengths_rows() {
                assert_eq!(
                    said_by::<T>(&scaled(&[&form])).0,
                    class,
                    "{}: {what}",
                    T::NAME
                );
            }
        }
        case::<geom_core::Sym<f64>>();
        case::<geom_core::Sym<Interval>>();
    }

    /// **A knot inserted in an edge moves no verdict and no record**: each row
    /// of [`two_lengths_rows`] cut in two at one place, over a point and over
    /// a box of a hundredth of ε about it, over norms of one and over norms
    /// that vary. Red where what a stretch is asked turns on the piece it is
    /// cut in.
    #[test]
    fn an_inserted_knot_moves_no_verdict() {
        fn case<T: Decide + Debug>(about: impl Fn(f64) -> T) {
            let e = band().zero();
            for (what, form, class) in two_lengths_rows() {
                let whole = Bern::of(form.iter().map(|b| about(b * e)));
                let plain = said_by(std::slice::from_ref(&whole));
                assert_eq!(plain.0, class, "{}: {what}", T::NAME);
                for at in [0.25, 0.3, 0.5, 0.7] {
                    let cut = [whole.over(T::zero(), c(at)), whole.over(c(at), T::one())];
                    assert_eq!(said_by(&cut), plain, "{}: {what}, cut at {at}", T::NAME);
                }
                let square = Bern::of([1.0, 0.3, 4.0].map(c::<T>));
                let over = |ends: &[(T, T)]| {
                    let forms: Vec<_> = ends.iter().map(|&(a, b)| whole.over(a, b)).collect();
                    let mut cover = cover_of(&forms);
                    for (piece, &(a, b)) in cover.iter_mut().zip(ends) {
                        piece.down = vec![square.over(a, b)];
                    }
                    said_over(cover)
                };
                let plain = over(&[(T::zero(), T::one())]);
                for at in [0.25, 0.3, 0.5, 0.7] {
                    let cut = over(&[(T::zero(), c(at)), (c(at), T::one())]);
                    assert_eq!(cut, plain, "{}: {what}, varying, cut at {at}", T::NAME);
                }
            }
        }
        case::<f64>(|b| b);
        case::<Interval>(|b| Interval::from_bounds(b, b));
        let w = 0.01 * band().zero();
        case::<Interval>(|b| Interval::from_bounds(b - w, b + w));
    }

    /// **Two crossings of opposite sign that abut are a change of sign, with a
    /// stretch elsewhere left open or without** (C7): what is open there adds
    /// to neither length, and takes from neither. Where every piece crosses
    /// there is none but the jump, which is named apart. Red where the open
    /// stretch leaves the edge undecided.
    #[test]
    fn a_jump_beside_an_open_stretch_is_a_change_of_sign() {
        fn case<T: Decide + Debug>() {
            let jump = [vec![50.0], vec![-50.0]];
            for (beside, reads) in [
                (vec![], "crossings"),
                (vec![vec![-40.0]], "crossings"),
                (vec![vec![5.0]], "mixed"),
                (vec![vec![-5.0], vec![5.0]], "mixed"),
                (vec![vec![-50.0, 5.0]], "mixed"),
                (vec![vec![0.5]], "mixed"),
            ] {
                let mut forms: Vec<Vec<f64>> = jump.iter().cloned().chain(beside).collect();
                for _ in 0..2 {
                    let each: Vec<&[f64]> = forms.iter().map(Vec::as_slice).collect();
                    let got = said_by::<T>(&scaled(&each)).0;
                    assert_eq!(got, reads, "{}: {forms:?}", T::NAME);
                    forms.reverse();
                }
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **A lean is measured across the reach's upper bound**
    /// ([`Factor::lean_arm`]): with a reach known only to lie between 1 and 4,
    /// a lean of 0.5ε at 1 is 2ε at 4, and is not conceded; at a reach of 1
    /// it is, and so is one of 0.2ε at either. At an end of the edge, inside
    /// it, and over a box. Red where a lean is metered at the reach's lower
    /// bound.
    #[test]
    fn a_lean_is_measured_across_the_reachs_upper_bound() {
        fn case<T: Decide + Debug>() {
            let lever = geom_core::test_support::fixture_lever::<T>(T::one());
            let above = above(4.0);
            for (lean, wide) in [(-0.5, false), (-0.2, true)] {
                for form in [
                    vec![lean, 40.0],
                    vec![40.0, lean],
                    vec![400.0, -400.0 + 2.0 * lean, 400.0],
                ] {
                    let forms = scaled::<T>(&[&form]);
                    let exact = stated(&forms);
                    assert!(crossing(&exact), "{form:?}: {exact:?}");
                    let arms = ContactArms {
                        crossing: LazyArm::known(lever),
                        touching: crate::ReachBounds::lazy(lever, &above),
                    };
                    let lazy = stated_over(&forms, arms);
                    assert_eq!(crossing(&lazy), wide, "{form:?}: {lazy:?}");
                    assert_eq!(lazy.is_err(), !wide, "{form:?}: {lazy:?}");
                }
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **One factor within ε is enough for a lean, and none for a parting**:
    /// the margin is the least of its factors'. A sine that leans 5ε against
    /// the crease beside a ruling whose arm is a tenth there is no more than
    /// 0.5ε against it. Red where the sine alone is asked.
    #[test]
    fn one_factor_within_eps_settles_a_lean() {
        let e = band().zero();
        for (at_apex, crease) in [(0.1, true), (1.0, false)] {
            let mut cover = cover_of(&[Bern::of(vec![-5.0 * e, 400.0 * e])]);
            cover[0].rulings.push(Ruling {
                scale: Bern::line(at_apex, 1.0),
                arm: geom_core::test_support::fixture_lever(1.0),
            });
            let got = decide_cover(cover, unit_arms(), None, band());
            assert_eq!(crossing(&got), crease, "{at_apex}: {got:?}");
        }
    }

    /// **A piece a box leaves wide at both ends is halved while a lean toward
    /// either side is open**: one whose sine may rise from zero at each end,
    /// and never leans past ε against the crease. Red where the halving stops
    /// at a piece for its ends' partings alone.
    #[test]
    fn a_piece_wide_at_both_ends_is_halved_for_its_lean() {
        let e = band().zero();
        let form = [
            (0.0, 2.52),
            (67.4, 69.8),
            (2.9, 296.0),
            (91.6, 95.5),
            (0.0, 14.8),
        ];
        let form = form.map(|(lo, hi)| Interval::from_bounds(lo * e, hi * e));
        assert_eq!(said_by(&[Bern::of(form.iter().copied())]).0, "positive");
    }

    /// Whether the folded faces of the crease of `forms`, each a piece's sine
    /// over the root of the form beside it, open from the ends of the edge,
    /// their normals' cosine `cosine`, their senses one.
    fn opens<T: Decide>(
        forms: &[(Bern<T>, Bern<T>)],
        cosine: f64,
        ends: Ends,
        arms: ContactArms<'_, T>,
    ) -> Result<(), Indeterminate> {
        let sines: Vec<_> = forms.iter().map(|(sine, _)| sine.clone()).collect();
        let mut cover = cover_of(&sines);
        for (piece, (_, square)) in cover.iter_mut().zip(forms) {
            piece.down = vec![square.clone()];
            piece.facing = Some(Facing {
                form: Bern::constant(c(cosine)),
                squares: vec![Bern::constant(T::one()); 2],
            });
        }
        let crease = Folded {
            sign: NonzeroSign::Positive,
            senses_agree: true,
            ends,
        };
        opens_from_ends(cover, crease, arms, None, band())
    }

    /// What it is, each piece's sine in units of ε and the form it is over the
    /// root of, and whether faces folded so open from the ends of the edge.
    type FoldRow = (&'static str, Vec<(Vec<f64>, Vec<f64>)>, bool);

    /// Creases whose norms are one throughout, then ones whose walls widen or
    /// narrow along the edge: there the sine rises and falls as they do,
    /// however its numerator runs.
    fn fold_rows() -> Vec<FoldRow> {
        let even = [
            ("past the band throughout", vec![vec![40.0, 50.0]], true),
            ("opening at first order", vec![vec![0.0, 400.0]], true),
            ("at third order", vec![vec![0.0, 0.0, 0.0, 400.0]], true),
            ("from inside the band", vec![vec![5.0, 40.0]], true),
            ("from both ends", vec![vec![0.0, 400.0, 0.0]], true),
            ("a dip to zero", vec![vec![400.0, -400.0, 400.0]], false),
            (
                "a dip into the band",
                vec![vec![400.0, -390.0, 400.0]],
                false,
            ),
            (
                "a dip that stays past it",
                vec![vec![400.0, -360.0, 400.0]],
                true,
            ),
            (
                "opening, then a dip",
                vec![vec![0.0, 400.0], vec![400.0, -400.0, 400.0]],
                false,
            ),
            (
                "closing by 2 on the way",
                vec![vec![0.0, 5.0], vec![5.0, 3.0], vec![3.0, 40.0]],
                false,
            ),
            (
                "by half of one",
                vec![vec![0.0, 5.0], vec![5.0, 4.5], vec![4.5, 40.0]],
                true,
            ),
            (
                "by half of one, four times over",
                vec![
                    vec![0.0, 5.0],
                    vec![5.0, 4.5],
                    vec![4.5, 4.0],
                    vec![4.0, 3.5],
                    vec![3.5, 3.0],
                    vec![3.0, 40.0],
                ],
                false,
            ),
            (
                "falling at a joint",
                vec![vec![0.0, 8.0], vec![3.0, 40.0]],
                false,
            ),
            (
                "together over half of it, then opening",
                vec![vec![0.0, 0.0], vec![0.0, 400.0]],
                true,
            ),
        ];
        let even = even.into_iter().map(|(what, forms, passes)| {
            let forms = forms.into_iter().map(|form| (form, vec![1.0]));
            (what, forms.collect(), passes)
        });
        let widening = vec![1e-4, 2.0, 1e-4];
        let varying = [
            (
                "level, over walls that widen and narrow again",
                vec![(vec![0.5], widening.clone())],
                false,
            ),
            (
                "touching halfway there",
                vec![(vec![0.5, -0.5, 0.5], widening)],
                false,
            ),
            (
                "falling from 8 to 1 as the walls widen, then opening",
                vec![
                    (vec![0.8, 0.8], vec![1e-2, 0.64]),
                    (vec![0.8, 400.0], vec![0.64]),
                ],
                false,
            ),
            (
                "opening, over walls that narrow faster than it falls",
                vec![(vec![5.0, 3.0], vec![1.0, 1e-4])],
                true,
            ),
        ];
        even.chain(varying).collect()
    }

    /// **A stretch where folded faces come close has to run from an end of
    /// the edge, and open from it** ([`fold`]): each row of
    /// [`fold_rows`], from either end, cut again, and over boxes. The same
    /// faces lying flat are asked nothing, and round a closed rim, which has
    /// no end, no short stretch passes. Nothing is recorded where it passes,
    /// and one escalation or more where it does not. Red where the run is
    /// read up to the first piece past the band alone, where a fall is summed
    /// over one piece alone or not across a joint, where it is the numerator's
    /// and not the sine's, and where a rim is read as having ends.
    #[test]
    fn folded_faces_have_to_open_from_an_end() {
        fn case<T: Decide + Debug>(about: impl Fn(f64) -> T) {
            let e = band().zero();
            for (what, forms, passes) in fold_rows() {
                let mut mirrored = forms.clone();
                mirrored.reverse();
                for (sine, square) in &mut mirrored {
                    sine.reverse();
                    square.reverse();
                }
                for forms in [forms, mirrored] {
                    let of = |(sine, square): &(Vec<f64>, Vec<f64>)| {
                        let sine = sine.iter().map(|b| about(b * e));
                        (Bern::of(sine), Bern::of(square.iter().map(|&b| c(b))))
                    };
                    let whole: Vec<(Bern<T>, Bern<T>)> = forms.iter().map(of).collect();
                    let mut cut = whole.clone();
                    let (sine, square) = cut.remove(0);
                    for (from, to) in [(c(0.3), T::one()), (T::zero(), c(0.3))] {
                        cut.insert(0, (sine.over(from, to), square.over(from, to)));
                    }
                    for forms in [whole, cut] {
                        let read = |cosine, ends| {
                            let bracket = geom_core::k_stats::Bracket::open();
                            let got = opens(&forms, cosine, ends, unit_arms());
                            let log = bracket.finish();
                            let clean = log.verdicts.is_empty() && log.escalations.is_empty();
                            assert!(got.is_err() || clean, "{what}: {log:?}");
                            assert_eq!(got.is_err(), !log.escalations.is_empty(), "{what}");
                            got.is_ok()
                        };
                        let name = T::NAME;
                        assert_eq!(read(-1.0, Ends::Vertices), passes, "{name}: {what}");
                        assert!(read(1.0, Ends::Vertices), "{name}: {what}, flat");
                        assert!(read(1.0, Ends::None), "{name}: {what}, a flat rim");
                        let throughout = what == "past the band throughout"
                            || what == "a dip that stays past it";
                        assert_eq!(read(-1.0, Ends::None), throughout, "{name}: {what}, a rim");
                    }
                }
            }
        }
        case::<f64>(|b| b);
        case::<Interval>(|b| Interval::from_bounds(b, b));
        let w = 0.01 * band().zero();
        case::<Interval>(|b| Interval::from_bounds(b - w, b + w));
    }

    /// **Which end of the edge is read first decides nothing, where the
    /// reads run out too**: a piece whose sign changes near one end, beside
    /// one to thirty that lean in the band to the side it turns to and that no
    /// halving decides, reads one class from either end. Red where the reads
    /// left over in a round go to the pieces that come first in it.
    #[test]
    fn a_cover_reads_alike_from_either_end_when_its_reads_run_out() {
        let arm = geom_core::Lever::curvature_radius(1.0);
        let arms = ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        };
        let in_band = 0.5 * (band().zero() + band().escalate());
        let mut seen = [0; 2];
        for undecided in 1..=30_u32 {
            for past in [0.3, 0.1, 0.03, 0.01] {
                let read = |back: bool| {
                    let mut forms = vec![vec![1.0, -past]];
                    forms.extend((0..undecided).map(|_| vec![-in_band]));
                    if back {
                        forms.reverse();
                        forms.iter_mut().for_each(|form| form.reverse());
                    }
                    let cover = forms.into_iter().zip(0..).map(|(form, k)| {
                        Piece::first(
                            k,
                            ParamMap::Affine(0.0, 1.0),
                            Bern::of(form),
                            (vec![Bern::constant(1.0)], vec![Bern::constant(1.0)]),
                            Regular::ByConstruction,
                        )
                    });
                    decide_cover(cover.collect(), arms, None, band())
                };
                let (there, back) = (read(false), read(true));
                let mixed = |got: &Result<_, _>| matches!(got, Ok(Contact::Mixed { .. }));
                assert!(mixed(&there) || there.is_err(), "{there:?}");
                assert_eq!(mixed(&there), mixed(&back), "{undecided} undecided, {past}");
                seen[usize::from(mixed(&there))] += 1;
            }
        }
        assert!(seen.iter().all(|&n| n > 0), "undecided, mixed: {seen:?}");
    }

    /// **An open cut's pairing is asked whether it leans, and adds nothing to
    /// the record**: over an edge that closes at its start, a pairing that
    /// parts as the pieces beside it do, or stays within ε, leaves the record
    /// one crossing alone, though it is the closest; one that parts the other
    /// way, or leans so by more than ε, leaves the edge unread. Each at either
    /// place in the hand order. Red if a pairing at odds is passed over, or
    /// an agreeing one goes on the record.
    #[test]
    fn an_open_pairing_beside_a_closing_end() {
        let arm = geom_core::Lever::curvature_radius(1.0);
        let arms = ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        };
        let read = |odd: f64, swapped: bool| {
            let one = || vec![Bern::constant(1.0)];
            let piece = |origin: u32, form: Vec<f64>, open: bool| Piece {
                open: open.then_some(Reading {
                    cut: 0,
                    laid: false,
                }),
                ..Piece::first(
                    origin,
                    ParamMap::Affine(1.0, f64::from(origin)),
                    Bern::of(form),
                    (one(), one()),
                    Regular::ByConstruction,
                )
            };
            let mut pairs = vec![piece(1, vec![1.0], true), piece(2, vec![odd], true)];
            if swapped {
                pairs = vec![piece(1, vec![odd], true), piece(2, vec![1.0], true)];
            }
            let mut cover = vec![piece(0, vec![0.0, 1.0], false)];
            cover.append(&mut pairs);
            cover.push(piece(3, vec![1.0], false));
            let bracket = geom_core::k_stats::Bracket::open();
            let got = decide_cover(cover, arms, None, band());
            (got, bracket.finish())
        };
        let e = band().zero();
        for swapped in [false, true] {
            for odd in [0.01, 5.0 * e, 0.0, -0.5 * e] {
                let (got, log) = read(odd, swapped);
                assert!(crossing(&got), "{odd}: {got:?}");
                let kept: Vec<_> = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
                assert_eq!(kept, [(ContactRead::Crossing.erased(), Sign::Positive)]);
            }
            for odd in [-0.01, -5.0 * e] {
                let (got, log) = read(odd, swapped);
                let Err(cause) = got else {
                    panic!("{odd}: {got:?}")
                };
                assert_eq!(cause.predicate, ContactRead::RowOrder.erased(), "{odd}");
                assert!(log.verdicts.is_empty(), "{odd}: {log:?}");
            }
        }
    }

    /// **An open cut's pairings are in the cover's one decision, and leave
    /// its record as it is without them**: a box can leave a cut open that
    /// its member decides, and the two record alike, for a crossing and for
    /// a touch. Red where a pairing is recorded beside the pieces.
    #[test]
    fn a_covers_record_is_the_same_across_an_open_cut() {
        let arm = geom_core::Lever::curvature_radius(1.0);
        let arms = ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        };
        let within = 0.1 * band().zero();
        for (lean, name) in [(1.0, ContactRead::Crossing), (within, ContactRead::Touch)] {
            let pairing = if lean == 1.0 { 0.5 * lean } else { 2.0 * lean };
            let read = |pairings: &[f64]| {
                let piece = |k: usize, form: f64, open: bool| Piece {
                    open: open.then_some(Reading {
                        cut: 0,
                        laid: false,
                    }),
                    ..Piece::first(
                        u32::try_from(k).unwrap(),
                        ParamMap::Affine(1.0, 0.0),
                        Bern::of(vec![form]),
                        (vec![Bern::constant(1.0)], vec![Bern::constant(1.0)]),
                        Regular::ByConstruction,
                    )
                };
                let mut cover = vec![piece(0, lean, false)];
                let open = pairings.iter().enumerate();
                cover.extend(open.map(|(k, &form)| piece(k + 1, form, true)));
                cover.push(piece(pairings.len() + 1, lean, false));
                let bracket = geom_core::k_stats::Bracket::open();
                let got = decide_cover(cover, arms, None, band());
                assert!(got.is_ok(), "{got:?}");
                let log = bracket.finish();
                assert!(log.escalations.is_empty(), "{log:?}");
                let [only] = log.verdicts.as_slice() else {
                    panic!("one decision: {:?}", log.verdicts)
                };
                (only.predicate, only.sign)
            };
            let (plain, across) = (read(&[]), read(&[lean, pairing]));
            assert_eq!(plain.0, name.erased());
            assert_eq!(plain, across);
        }
    }

    /// **No side is read out of a vanished normal**: a crease that
    /// closes to nothing at the corner a wall narrows to, whose sine and
    /// normal are zero there but for their rounding. The numbers are the
    /// ones a loft of a hexagon to a triangle holds. The stretch by the
    /// corner is undecided, and the turn bound's to read. Red (a change of
    /// sign) where a half's crossing is read by its angle alone
    /// ([`WallRun`]).
    #[test]
    fn a_wall_narrowed_to_a_corner_has_no_side_there() {
        let up = Bern::of(vec![14.0; 3]);
        let normals = [
            vec![
                122.38268590217999,
                96.31088913245546,
                74.18935010153808,
                56.018068809427845,
                41.797045256124775,
                31.526279441628844,
                25.205771365940063,
            ],
            vec![
                75.61731409782014,
                50.41154273188009,
                30.246925639128058,
                15.123462819564027,
                5.041154273188011,
                6.775564201888544e-16,
                1.5696428324133273e-31,
            ],
        ]
        .map(Bern::of);
        let sine = Bern::of(vec![
            15.588457268119907,
            9.353074360871947,
            4.676537180435973,
            1.5588457268119922,
            6.246997274187551e-16,
            -4.292150417067252e-16,
        ]);
        let runs = [0, 1].map(|wall| WallRun {
            rows: vec![(normals[wall].clone(), Bern::constant(1.0))],
            weight: Bern::constant(1.0),
            tangent: up.clone(),
        });
        let piece = Piece {
            runs: runs.to_vec(),
            ..Piece::first(
                0,
                ParamMap::Affine(0.0, 1.0),
                sine,
                (vec![up], normals.to_vec()),
                Regular::Decided,
            )
        };
        let got = decide_cover(vec![piece], unit_arms(), None, band());
        assert!(got.is_err(), "{got:?}");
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
        let spheroid = |a: f64, c: f64| Surface::Spheroid {
            frame: frame([0.0; 3], [0.0, 0.0, 1.0]),
            radii: geom::SpheroidRadii::fixture(a, c, Tol::witness()),
        };
        let cases: [KindCase; 9] = [
            (
                "a long spheroid's parallel",
                spheroid(1.0, 1.5),
                circle(1.5 * h, s),
                (0.2, 2.0),
            ),
            (
                "a flat spheroid's parallel",
                spheroid(2.0, 0.5),
                circle(0.5 * h, 2.0 * s),
                (0.2, 2.0),
            ),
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
                // The canonical form's, turned to the world, times the
                // weight's power and the half that this one leaves out.
                let frame = face.frame().unwrap();
                let axes = [frame.u_ref(), frame.v_ref(), frame.axis()];
                let [lx, ly, lz] = axes.map(|e| (point - frame.origin()).dot(e));
                let form = Meters::of(face, Locus::Carrier, |x| x).unwrap().form();
                let home = form.gradient(Vec3::new(lx, ly, lz));
                let home = axes[0] * home.x + axes[1] * home.y + axes[2] * home.z;
                let factor = match form {
                    CanonicalSurface::Plane => 1.0,
                    CanonicalSurface::Torus { .. } => q.powi(3),
                    _ => 0.5 * q,
                };
                let miss = (field - home * factor).norm();
                assert!(
                    miss < 1e-12 * field.norm().max(1.0),
                    "{what} at {x}: {field:?} against {factor}·{home:?}"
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

    /// **A contact left undecided is on the log**, at both scalars:
    /// two planes square to each other are decided no touch at a reach of
    /// one, and their crossing is unread where the caller's arm is not
    /// read, or is in band at an arm of three bands. Either way the log
    /// holds one escalation, and the reader hands it back. Red (an empty
    /// log) where an undecided piece records its touches alone.
    #[test]
    fn a_contact_left_undecided_is_on_the_log() {
        fn case<T: Decide + Debug>(at: &str, arm: Option<f64>) {
            let (got, log) = logged(
                [
                    &plane::<T>([0.0; 3], [0.0, 0.0, 1.0]),
                    &plane([0.0; 3], [1.0, 0.0, 0.0]),
                ],
                &line([0.0; 3], [0.0, 1.0, 0.0]),
                (-1.0, 1.0),
                arm,
            );
            let cause = got.expect_err("no arm decides the crossing");
            assert_eq!(cause.predicate, ContactRead::Crossing.erased(), "{at}");
            assert_eq!(format!("{log:?}"), format!("{:?}", [cause]), "{at}");
        }
        for arm in [None, Some(3.0 * band().zero())] {
            case::<f64>("f64", arm);
            case::<Interval>("Interval", arm);
        }
    }

    /// The crossing of one factor whose sine runs straight from `ends.0` to
    /// `ends.1`, at an arm of one: its cause, the one escalation logged,
    /// with no verdict of an attempt beside it.
    fn unread_crossing<T: Decide + Debug>(ends: (f64, f64)) -> Indeterminate {
        let arm = geom_core::test_support::fixture_lever(T::one());
        let factor = Factor {
            form: Bern::line(c::<T>(ends.0), c(ends.1)),
            crossing: CrossingArm::Folded(LazyArm::known(arm), None),
            touching: crate::ReachBounds::exact(arm),
            vanishing: None,
        };
        let bracket = geom_core::k_stats::Bracket::open();
        let norms = Norms {
            least: T::one(),
            most: T::one(),
            run: None,
        };
        let got = crossing_sign(&[factor], norms, band());
        let log = bracket.finish();
        let cause = got.expect_err("neither sign is decided");
        let logged: Vec<_> = log.escalations.iter().map(|e| e.source).collect();
        assert_eq!(format!("{logged:?}"), format!("{:?}", [cause]));
        assert!(log.verdicts.is_empty(), "{:?}", log.verdicts);
        cause
    }

    /// **A piece whose sine turns quotes the positive sign's rejection**:
    /// each sign is decided against, so there is no reading left open.
    #[test]
    fn a_crossing_decided_against_both_ways_quotes_a_rejection() {
        for cause in [
            unread_crossing::<f64>((-0.5, 1.0)),
            unread_crossing::<Interval>((-0.5, 1.0)),
        ] {
            assert_eq!(cause.margin.rejected_sign(), Some(Sign::Negative));
        }
    }

    /// **A form that is zero at an end is the place there times the form with
    /// that zero off it**, at every place, and the zero coefficient, a digit of
    /// rounding here, is not read. Red where a coefficient keeps its scale, or
    /// takes the other end's.
    #[test]
    fn a_form_with_its_zero_off_is_the_form_over_the_place() {
        let noise = 1e-3;
        let form = |inner: [f64; 3], end: End| {
            let [a, b, c] = inner;
            Bern::of(match end {
                End::Start => vec![noise, a, b, c],
                End::Finish => vec![a, b, c, noise],
            })
        };
        for end in [End::Start, End::Finish] {
            let inner = [0.7, -1.3, 2.9];
            let off = form(inner, end).without_zero_at(end);
            let mut exact = form(inner, end);
            let (at, k) = match end {
                End::Start => (0, 0),
                End::Finish => (3, 3),
            };
            exact.0[k] = 0.0;
            assert!(
                off.at(f64::from(at / 3)).abs() > 1.0,
                "{end:?}: its own value there"
            );
            for i in 0..=8 {
                let x = f64::from(i) / 8.0;
                let place = match end {
                    End::Start => x,
                    End::Finish => 1.0 - x,
                };
                let apart = (place * off.at(x) - exact.at(x)).abs();
                assert!(apart < 1e-14, "{end:?} at {x}: {apart}");
            }
        }
    }

    /// **A crossing in band at every member is terminal at either sign**:
    /// the other sign is decided against, which no narrower box changes, so
    /// a drive refuses the leaf and does not split it. Red where a rejected
    /// sign counts as a reading left open.
    #[test]
    fn a_crossing_in_band_is_terminal_at_either_sign() {
        let end = 5.0 * band().zero();
        for ends in [(end, 1.0), (-end, -1.0)] {
            let cause = unread_crossing::<Interval>(ends);
            assert_eq!(cause.margin.rejected_sign(), None, "{ends:?}: {cause:?}");
            assert!(cause.terminal_sliver, "{ends:?}: {cause:?}");
        }
    }

    /// **At an arm that is a bound, a sign is never decided against**: what a
    /// read arm rejects past the band is left open there. Red where
    /// [`crosses`] reads the side its bound does not show.
    #[test]
    fn a_bound_arm_decides_no_sign_against() {
        let one = geom_core::test_support::fixture_lever(1.0);
        let norms = Norms {
            least: 1.0,
            most: 1.0,
            run: None,
        };
        for bound in [false, true] {
            let held = if bound {
                one.held_bound()
            } else {
                one.held_read()
            };
            let (cell, get) = (core::cell::OnceCell::new(), || Some(held));
            let over = |_| Some(held);
            let factor = |ends: (f64, f64)| Factor {
                form: Bern::line(ends.0, ends.1),
                crossing: CrossingArm::Folded(LazyArm::new(&cell, &get, &over), None),
                touching: crate::ReachBounds::exact(one),
                vanishing: None,
            };
            let turns = factor((-0.5, 1.0));
            for sign in [NonzeroSign::Positive, NonzeroSign::Negative] {
                let got = factor_crosses(&turns, sign, norms, band());
                assert_eq!(got.is_err(), bound, "{sign:?}: {got:?}");
                assert!(!matches!(got, Ok(true)), "{sign:?}: {got:?}");
            }
            let cause = crossing_sign(&[turns], norms, band()).expect_err("the sine turns");
            let rejected = (!bound).then_some(Sign::Negative);
            assert_eq!(cause.margin.rejected_sign(), rejected, "{cause:?}");
            assert!(!cause.terminal_sliver, "{cause:?}");
            // The shown side answers at either arm.
            let runs = factor((0.5, 1.0));
            assert_eq!(
                crossing_sign(&[runs], norms, band()),
                Ok(NonzeroSign::Positive)
            );
        }
    }

    /// [`contact_over`] on analytic faces in a frame of its own, at a reach
    /// of one: what it answers, and the escalations its log holds.
    #[allow(clippy::type_complexity)]
    fn logged<T: Decide>(
        faces: [&Surface<T>; 2],
        carrier: &Curve3<T>,
        span: (f64, f64),
        arm: Option<f64>,
    ) -> (Result<Contact<T>, Indeterminate>, Vec<Indeterminate>) {
        let arm = arm.map(|a| geom_core::test_support::fixture_lever(c::<T>(a)).held_read());
        let (cell, get) = (core::cell::OnceCell::new(), || arm);
        let over = |_| arm;
        let bracket = geom_core::k_stats::Bracket::open();
        let got = contact_over(
            [(faces[0], None), (faces[1], None)],
            carrier,
            (c(span.0), c(span.1)),
            ContactArms {
                crossing: LazyArm::new(&cell, &get, &over),
                touching: crate::ReachBounds::exact(geom_core::test_support::fixture_lever(
                    T::one(),
                )),
            },
            band(),
        )
        .expect("two analytic faces along a line or a conic");
        let log = bracket.finish();
        (got, log.escalations.iter().map(|e| e.source).collect())
    }

    /// **A touch left undecided is the
    /// log's first escalation, and the cause handed back**; the crossing's
    /// follows it. The driver reads the first alone. Red where the crossing
    /// is recorded or handed back ahead of the touch.
    #[test]
    fn an_undecided_touch_leads_the_log() {
        fn case<T: Decide + Debug>(at: &str) {
            let s = 3.0 * band().zero();
            let flat = plane::<T>([0.0; 3], [0.0, 0.0, 1.0]);
            let near = plane::<T>([0.0; 3], [s, 0.0, (1.0 - s * s).sqrt()]);
            let (got, log) = logged(
                [&flat, &near],
                &line([0.0; 3], [0.0, 1.0, 0.0]),
                (-1.0, 1.0),
                None,
            );
            let cause = got.expect_err("the sine is in band");
            let named: Vec<_> = log.iter().map(|e| e.predicate).collect();
            assert_eq!(
                named,
                [ContactRead::Touch, ContactRead::Crossing].map(|r| r.erased()),
                "{at}"
            );
            assert_eq!(format!("{cause:?}"), format!("{:?}", log[0]), "{at}");
        }
        case::<f64>("f64");
        case::<Interval>("Interval");
    }

    /// **The symbolic lane logs it too**:
    /// a sphere cut by a plane, with no arm and with one in band.
    #[test]
    fn a_contact_left_undecided_is_on_the_symbolic_log() {
        type S = geom_core::Sym<Interval>;
        let budget = geom_core::SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let ((), _) = geom_core::sym::with_session(budget, || {
            let ball = sphere::<S>([0.0; 3], 1.0);
            let lid = plane::<S>([0.0, 0.0, 0.5], [0.0, 0.0, 1.0]);
            for (arm, terminal) in [(None, false), (Some(3.0 * band().zero()), true)] {
                let (got, log) = logged(
                    [&ball, &lid],
                    &circle(0.5, 0.75_f64.sqrt()),
                    (0.1, 3.0),
                    arm,
                );
                let cause = got.expect_err("no arm decides the crossing");
                assert_eq!(format!("{log:?}"), format!("{:?}", [cause]));
                assert_eq!(cause.terminal_sliver, terminal, "{arm:?}");
            }
        });
    }

    /// **The cause quotes the reading that left the crossing open**, whichever
    /// sign the faces cross with: a piece whose sine rises from `5ε` at one
    /// end far past the band. Turning the sine over turns the crossing's sign
    /// and nothing else, and either way the cause offers a tolerance, but at
    /// the least ε, which has none finer to offer. Red where the cause quotes
    /// the first attempt whatever it ended on: with the crossing negative that
    /// is the positive sign's rejection, which offers none.
    #[test]
    fn the_cause_quotes_the_reading_left_open_at_either_sign() {
        for sign in [1.0, -1.0] {
            let cover = cover_of(&scaled::<f64>(&[&[5.0 * sign, 400.0 * sign]]));
            let bracket = geom_core::k_stats::Bracket::open();
            let got = classify(&cover[0], unit_arms(), None, band());
            let log: Vec<_> = bracket.finish().escalations;
            let PieceRead::Undecided(Open { cause, .. }) = got else {
                panic!("the end's sine is in band: {got:?}")
            };
            let log: Vec<_> = log.iter().map(|e| e.source).collect();
            assert_eq!(format!("{log:?}"), format!("{:?}", [cause]));
            assert_eq!(cause.margin.rejected_sign(), None, "{cause:?}");
            let finer = geom_core::Tol::witness().eps() > test_utils::least_eps();
            assert_eq!(
                cause
                    .ending("shorten the edge")
                    .contains("tighten the tolerance"),
                finer,
                "{cause:?}"
            );
        }
    }

    // -----------------------------------------------------------------
    // A spline wall's row
    // -----------------------------------------------------------------

    /// The clamped knots `values` at `T`.
    fn knots<T: Decide>(values: Vec<f64>, degree: usize) -> geom_core::spline::Knots<T> {
        let kv = geom_core::spline::KnotVector::clamped(values, degree).unwrap();
        geom_core::spline::Knots::from(kv).fixture_at(T::from_f64)
    }

    /// The knots of one Bézier span of `n` control points.
    fn bezier<T: Decide>(n: usize) -> geom_core::spline::Knots<T> {
        let ends = |x: f64| core::iter::repeat_n(x, n);
        knots(ends(0.0).chain(ends(1.0)).collect(), n - 1)
    }

    /// A wall over `[0, 1]²` whose `v`-start row is an edge: `rows[j]` its
    /// net row `j`, along `u`, each direction one Bézier span.
    fn wall_of<T: Decide>(rows: &[&[[f64; 3]]]) -> Surface<T> {
        let nu = rows[0].len();
        let control: Vec<Point3<T>> = (0..nu)
            .flat_map(|i| rows.iter().map(move |row| p(row[i])))
            .collect();
        let weights = vec![T::one(); control.len()];
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(bezier(nu), bezier(rows.len()), control, weights).unwrap(),
        ))
    }

    /// `face`'s `image` of `carrier` over `(0, 1)`, certified.
    fn held<T: Decide>(
        face: &Surface<T>,
        carrier: &Curve3<T>,
        image: crate::Pcurve<T>,
    ) -> crate::PcurveCache<T> {
        crate::PcurveCache::certify(image, T::zero(), T::one(), carrier, face, band())
            .expect("the face holds the edge")
    }

    /// A spline wall's `v`-start row as an edge's image over `(0, 1)`. It is
    /// certified on a flat wall, and stands for that row of any wall, one
    /// whose own row is off the edge included.
    fn start_row<T: Decide>() -> crate::PcurveCache<T> {
        let wall = wall_of(&[
            &[[0.0, 0.0, 0.0], [1.0, 0.0, 0.0]],
            &[[0.0, 1.0, 0.0], [1.0, 1.0, 0.0]],
        ]);
        let image = crate::Pcurve::iso_row(c(0.0), (c(0.0), c(1.0)), (c(0.0), c(1.0)));
        held(&wall, &line([0.0; 3], [1.0, 0.0, 0.0]), image)
    }

    /// Two faces along the `x` axis from `0` to `1`, each a spline wall's
    /// `v`-start row or a plane.
    fn read_row<T: Decide>(faces: [&Surface<T>; 2]) -> Result<Contact<T>, Indeterminate> {
        let arm = geom_core::test_support::fixture_lever(T::one());
        let arms = ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        };
        let row = crate::Pcurve::iso_row(T::zero(), (T::zero(), T::one()), (T::zero(), T::one()));
        let axis = line([0.0; 3], [1.0, 0.0, 0.0]);
        let rows = faces.map(|f| f.spline_chart().map(|_| held(f, &axis, row.clone())));
        contact_over(
            [(faces[0], rows[0].as_ref()), (faces[1], rows[1].as_ref())],
            &axis,
            (T::zero(), T::one()),
            arms,
            band(),
        )
        .expect("a row against a plane or another row")
    }

    /// The plane `z = 0`.
    fn floor<T: Decide>() -> Surface<T> {
        plane([0.0; 3], [0.0, 0.0, 1.0])
    }

    const AXIS: [[f64; 3]; 2] = [[0.0; 3], [1.0, 0.0, 0.0]];

    /// **A row whose chart normal vanishes along all of it is no touch.**
    /// The upright wall `(u, 0, v²)`, its first two net rows equal, stands
    /// at a right angle on the floor: its `S_v` is zero along the row, so
    /// the sine's numerator is exactly zero and so is its norm, and `0/0`
    /// decides nothing. Neither does the same row beside a second chart,
    /// nor a wall leaving its row along the row itself, on a slant whose
    /// normal is zero only to rounding. The same wall at `v` for `v²`
    /// crosses. Red where an exactly zero sine is conceded whatever its
    /// norms.
    #[test]
    fn a_row_whose_normal_vanishes_along_it_reads_no_touch() {
        fn cases<T: Decide + Debug>() {
            let raised = [[0.0, 0.0, 1.0], [1.0, 0.0, 1.0]];
            let flat = [[0.0, 1.0, 0.0], [1.0, 1.0, 0.0]];
            let doubled = wall_of::<T>(&[&AXIS, &AXIS, &raised]);
            let unread = |what: &str, got: Result<Contact<T>, Indeterminate>| {
                assert!(got.is_err(), "{}: {what}: {got:?}", T::NAME);
            };
            unread("on the floor", read_row([&doubled, &floor()]));
            unread(
                "beside a flat chart",
                read_row([&doubled, &wall_of(&[&AXIS, &flat])]),
            );
            let plain = read_row([&wall_of::<T>(&[&AXIS, &raised]), &floor()]);
            assert!(crossing(&plain), "{}: at `v`: {plain:?}", T::NAME);
        }
        cases::<f64>();
        cases::<Interval>();
        cases::<geom_core::Dual64>();
        let along = |k: f64| [0.6 * k, 0.8 * k, 0.0];
        let slant = wall_of::<f64>(&[
            &[along(0.0), along(1.0)],
            &[along(0.1), along(1.3)],
            &[[0.0, 0.0, 1.0], [0.6, 0.8, 1.0]],
        ]);
        let got = read_slant(&slant, [0.6, 0.8, 0.0]);
        assert!(got.is_err(), "leaving along the row: {got:?}");
    }

    /// A wall over `[0, 1]²` whose `v`-start row is an edge: `rows[j]` its
    /// net row `j` along `u`, weighed `along[i]·across[j]`.
    fn weighed<T: Decide>(rows: &[&[[f64; 3]]], along: &[f64], across: &[f64]) -> Surface<T> {
        let net = || (0..along.len()).flat_map(|i| (0..rows.len()).map(move |j| (i, j)));
        let control = net().map(|(i, j)| p(rows[j][i])).collect();
        let weights = net().map(|(i, j)| c(along[i] * across[j])).collect();
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(bezier(along.len()), bezier(rows.len()), control, weights)
                .unwrap(),
        ))
    }

    /// The faces' contact along `carrier` over `(0, 1)`, a wall's image of
    /// it `image`'s, at a reach of one.
    fn read_images<T: Decide>(
        faces: [&Surface<T>; 2],
        carrier: &Curve3<T>,
        image: impl Fn(&Surface<T>) -> crate::Pcurve<T>,
    ) -> Option<Result<Contact<T>, Indeterminate>> {
        let arm = geom_core::test_support::fixture_lever(T::one());
        let arms = ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        };
        let images = faces.map(|f| f.spline_chart().map(|_| held(f, carrier, image(f))));
        contact_over(
            [
                (faces[0], images[0].as_ref()),
                (faces[1], images[1].as_ref()),
            ],
            carrier,
            (T::zero(), T::one()),
            arms,
            band(),
        )
    }

    /// **A row a wall leaves in no direction reads no class, whatever its
    /// rounding says.** An upright wall whose first two net rows hold the
    /// same points under unequal weights: the derivative across the row is
    /// zero in exact arithmetic and about `1e-17` at `f64`, of any
    /// direction. It stands square on the floor and on a flat wall holding
    /// its row; straight rows, and arcs posed off the axes, the arc row's
    /// partner in its plane. The straight one with two weights equal
    /// along the row and unequal across is the case read a touch and
    /// certified. The same walls with the doubled row parted read their
    /// right angle. Red where the norms are divided by with no direction
    /// decided.
    #[test]
    fn a_row_left_only_by_rounding_reads_no_class() {
        fn cases<T: Decide + Debug>() {
            let weights = [
                [0.1, 0.3, 1.0],
                [0.9, 1.3, 0.35],
                [0.7, 1.1, 0.6],
                [1.0, 0.7, 1.0],
            ];
            // A step across the row apart: zero, and a tenth of a metre.
            for (parted, across) in [0.0, 0.1].into_iter().flat_map(|d| weights.map(|w| (d, w))) {
                let check = |what: &str, got: Option<Result<Contact<T>, Indeterminate>>| {
                    let read = got.as_ref().and_then(|got| got.as_ref().ok());
                    let right = if parted > 0.0 {
                        matches!(read, Some(Contact::Crossing(_)))
                    } else {
                        read.is_none()
                    };
                    assert!(right, "{}: {what}, {across:?}, {parted}: {got:?}", T::NAME);
                };
                let row = |z: f64| [[0.0, 0.1, z], [0.6, 0.9, z]];
                let flat = [[-0.8, 0.7, 0.0], [-0.2, 1.5, 0.0]];
                let up = weighed::<T>(&[&row(0.0), &row(parted), &row(1.0)], &[1.0; 2], &across);
                let lying = weighed(&[&row(0.0), &flat], &[1.0; 2], &[across[0], 1.0]);
                let carrier = line([0.0, 0.1, 0.0], [0.6, 0.8, 0.0]);
                let image = |_: &Surface<T>| {
                    let ends = (T::zero(), T::one());
                    crate::Pcurve::iso_row(T::zero(), ends, ends)
                };
                check(
                    "on the floor",
                    read_images([&up, &floor()], &carrier, image),
                );
                check("on a wall", read_images([&up, &lying], &carrier, image));

                // An arc of a radian about `a × b` through a point off the
                // axes, from `a`.
                let a = Vec3::new(0.36, 0.48, 0.8);
                let b = Vec3::new(0.8, -0.6, 0.0);
                let n = a.cross(b);
                let (reach, w) = (1.0 / 0.5_f64.cos(), 0.5_f64.cos());
                let ring = |r: f64, z: f64| {
                    [(0.0_f64, 1.0), (0.5, reach), (1.0, 1.0)].map(|(t, k)| {
                        let q = a * (r * k * t.cos()) + b * (r * k * t.sin()) + n * z;
                        [q.x + 0.3, q.y - 0.7, q.z + 0.2]
                    })
                };
                let along = [1.0, w, 1.0];
                let rows = [ring(1.0, 0.0), ring(1.0, parted), ring(1.0, 1.0)];
                let up = weighed::<T>(&[&rows[0], &rows[1], &rows[2]], &along, &across);
                let lying = weighed(&[&rows[0], &ring(2.0, 0.0)], &along, &[across[0], 1.0]);
                let carrier = Curve3::circle(
                    p([0.3, -0.7, 0.2]),
                    v([n.x, n.y, n.z]),
                    geom_core::Size::fixture(T::one()),
                    v([a.x, a.y, a.z]),
                );
                let rim = |s: &Surface<T>| {
                    crate::edge_nurbs::pick_arc_rim(&carrier, (T::zero(), T::one()), s, band())
                        .unwrap()
                        .expect("the rim is a row of the ring")
                };
                let below = plane([0.3, -0.7, 0.2], [n.x, n.y, n.z]);
                check(
                    "an arc on its plane",
                    read_images([&up, &below], &carrier, rim),
                );
                check(
                    "an arc on a wall",
                    read_images([&up, &lying], &carrier, rim),
                );
            }
        }
        cases::<f64>();
        cases::<Interval>();
    }

    /// `wall`'s `v`-start row along `dir` against the floor.
    fn read_slant(wall: &Surface<f64>, dir: [f64; 3]) -> Result<Contact<f64>, Indeterminate> {
        let arm = geom_core::test_support::fixture_lever(1.0);
        let arms = ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        };
        let row = crate::Pcurve::iso_row(0.0, (0.0, 1.0), (0.0, 1.0));
        let carrier = line([0.0; 3], dir);
        contact_over(
            [(wall, Some(&held(wall, &carrier, row))), (&floor(), None)],
            &carrier,
            (0.0, 1.0),
            arms,
            band(),
        )
        .expect("a row against a plane")
    }

    /// **A wall collapsed to a point at its row's start reads both
    /// classes**, at a point, an enclosure and a dual alike: the triangle
    /// from the origin, whose chart normal vanishes there, so the sine's
    /// norm is unbounded beside it. Lying in the floor its sine is
    /// exactly zero, and it touches; leaning off the floor the sine's
    /// value at the vertex is exactly zero, and the edge crosses, read one
    /// order down there. Red where an exactly zero form is measured
    /// against the norm's bound, and at the dual where its zero is asked
    /// of the whole scalar.
    #[test]
    fn a_wall_collapsed_at_its_rows_start_reads_touch_and_crossing() {
        fn cases<T: Decide + Debug>() {
            let lying = wall_of::<T>(&[&AXIS, &[[0.0; 3], [1.0, 1.0, 0.0]]]);
            let got = read_row([&lying, &floor()]);
            assert!(touching(&got), "{}: in the floor: {got:?}", T::NAME);
            let leaning = wall_of::<T>(&[&AXIS, &[[0.0; 3], [1.0, 1.0, 1.0]]]);
            let got = read_row([&leaning, &floor()]);
            assert!(crossing(&got), "{}: off the floor: {got:?}", T::NAME);
        }
        cases::<f64>();
        cases::<Interval>();
        cases::<geom_core::Dual64>();
    }

    // -----------------------------------------------------------------
    // A spline carrier between two analytic faces
    // -----------------------------------------------------------------

    /// The integral spline of `degree` on `knots` through `control`.
    fn spline<T: Decide>(values: &[f64], degree: usize, control: &[[f64; 3]]) -> Curve3<T> {
        let kv = knots(values.to_vec(), degree);
        let points: Vec<Point3<T>> = control.iter().map(|&q| p(q)).collect();
        let weights = vec![T::one(); points.len()];
        Curve3::Nurbs(std::sync::Arc::new(
            geom::NurbsCurve3::new(kv, points, weights).unwrap(),
        ))
    }

    /// [`read`], where no means may reach.
    fn read_spline<T: Decide>(
        faces: [&Surface<T>; 2],
        carrier: &Curve3<T>,
    ) -> Option<Result<Contact<T>, Indeterminate>> {
        let arm = geom_core::test_support::fixture_lever(T::one());
        let arms = ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        };
        contact_over(
            [(faces[0], None), (faces[1], None)],
            carrier,
            (T::zero(), T::one()),
            arms,
            band(),
        )
    }

    /// **A row with no direction decided is on the log, once, and is the
    /// cause handed back.** The upright wall of
    /// [`a_row_left_only_by_rounding_reads_no_class`] on the floor: the
    /// reading that its row is regular is taken where the cut is made, and
    /// nothing is read of its sine after it. Red where the piece's record
    /// leaves it out, asks it again, or hands back another cause.
    #[test]
    fn a_row_with_no_direction_logs_its_cause_once() {
        fn case<T: Decide + Debug>() {
            let row = |z: f64| [[0.0, 0.1, z], [0.6, 0.9, z]];
            let across = [0.1, 0.3, 1.0];
            let up = weighed::<T>(&[&row(0.0), &row(0.0), &row(1.0)], &[1.0; 2], &across);
            let carrier = line([0.0, 0.1, 0.0], [0.6, 0.8, 0.0]);
            let ends = (T::zero(), T::one());
            let bracket = geom_core::k_stats::Bracket::open();
            let got = read_images([&up, &floor()], &carrier, |_| {
                crate::Pcurve::iso_row(T::zero(), ends, ends)
            });
            let log = bracket.finish();
            let cause = got
                .expect("a row against a plane")
                .expect_err("the wall leaves its row in no direction");
            assert_eq!(cause.predicate, ContactRead::RowRegular.erased());
            let logged: Vec<_> = log.escalations.iter().map(|e| e.source).collect();
            assert_eq!(
                format!("{logged:?}"),
                format!("{:?}", [cause]),
                "{}",
                T::NAME
            );
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **A reading not taken leaves nothing on the record**: two floors
    /// touch along a spline carrier, which a fit does not prove, so the
    /// touch is not handed back and its verdict is not logged. Red where
    /// the decided touch stays beside the turn bound's answer.
    #[test]
    fn a_touch_not_taken_leaves_no_verdict() {
        fn case<T: Decide + Debug>() {
            let xs = [0.0, 0.5, 1.0].map(|x| [x, 0.0, 0.0]);
            let carrier = spline::<T>(&[0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2, &xs);
            let resting = cylinder([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 1.0);
            let bracket = geom_core::k_stats::Bracket::open();
            let got = read_spline([&resting, &floor()], &carrier);
            let log = bracket.finish();
            assert!(got.is_none(), "{}: {got:?}", T::NAME);
            assert!(log.verdicts.is_empty(), "{}: {:?}", T::NAME, log.verdicts);
            assert!(log.escalations.is_empty(), "{}", T::NAME);
        }
        case::<f64>();
        case::<Interval>();
    }

    /// The sign of the crease that a cover of `form` alone is, at an arm and
    /// norms of one, with what was recorded of it.
    fn crease_of<T: Decide>(form: &[T]) -> (Option<NonzeroSign>, geom_core::k_stats::Recorded) {
        let bracket = geom_core::k_stats::Bracket::open();
        let got = stated(&[Bern::of(form.iter().copied())]);
        let sign = match got {
            Ok(Contact::Crossing(crossed)) => Some(crossed.sign),
            _ => None,
        };
        (sign, bracket.finish())
    }

    /// **An order one left undecided leaves nothing on the record.** A form
    /// of degree 12 whose slope at the start is conceded, and read twelve
    /// times over by order one: zero, up to 0.95 of the band's inner edge,
    /// where a member answers at order one, and wholly where order one stands
    /// in the band. Each records one sign and no escalation, as each end of
    /// its box does. Red where an end's reading goes on the record.
    #[test]
    fn an_order_one_left_undecided_leaves_nothing_on_the_record() {
        fn case<T: Decide>(slope: T) {
            let mut form = vec![T::one(); 13];
            (form[0], form[1]) = (T::zero(), slope);
            let (got, log) = crease_of(&form);
            assert_eq!(got, Some(NonzeroSign::Positive), "{}", T::NAME);
            assert!(log.escalations.is_empty(), "{}: {log:?}", T::NAME);
            let said: Vec<_> = log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect();
            let answer = [(ContactRead::Crossing.erased(), Sign::Positive)];
            assert_eq!(said, answer, "{}", T::NAME);
        }
        for (lo, hi) in [(0.0, 0.0), (0.0, 0.95), (0.2, 0.3)] {
            let (lo, hi) = (lo * band().zero(), hi * band().zero());
            case(lo);
            case(hi);
            case(Interval::from_bounds(lo, hi));
        }
    }

    /// **Whatever order answers, the sign is the form's at its far end**, so
    /// a box and its members never answer two signs. Cubics that vanish at
    /// the start, each coefficient zero, about either edge of the band, or
    /// large, of either sign, as numbers and as boxes about them. Red where
    /// an order's quotient leaves the last coefficient out.
    #[test]
    fn a_factor_read_one_order_down_has_its_far_ends_sign() {
        let (zero, escalate) = (band().zero(), band().escalate());
        let sizes = [
            0.0,
            0.3 * zero,
            0.9 * zero,
            0.7 * escalate,
            2.0 * escalate,
            0.5,
        ];
        let values: Vec<f64> = sizes.iter().flat_map(|&x| [x, -x]).skip(1).collect();
        let mut answered = [0; 2];
        for &a in &values {
            for &b in &values {
                for &c in &values {
                    // Within ε at the far end too, the sign is read between.
                    let far = match c {
                        c if c > zero => Some(NonzeroSign::Positive),
                        c if c < -zero => Some(NonzeroSign::Negative),
                        _ => None,
                    };
                    let form = [0.0, a, b, c];
                    let boxed = form
                        .map(|x: f64| Interval::from_bounds((0.5 * x).min(x), (0.5 * x).max(x)));
                    let read = [crease_of(&form), crease_of(&boxed)];
                    for ((got, log), count) in read.iter().zip(&mut answered) {
                        if let Some(sign) = got {
                            *count += 1;
                            assert!(far.is_none_or(|far| far == *sign), "{form:?}: {sign:?}");
                            assert!(log.escalations.is_empty(), "{form:?}: {log:?}");
                        }
                    }
                }
            }
        }
        assert!(answered.iter().all(|&n| n > 0), "{answered:?}");
    }

    /// **A box and its member record alike where the box halves an end piece
    /// that its member reads whole.** The form `x·q` with `q` rising from
    /// `slope`, and a coefficient of `q` a box about zero. From half again
    /// the band's outer edge the member answers at order one, and the box
    /// over a half, where the slope has halved too, at order two; from a
    /// slope far off the band both answer at order one, and the box's other
    /// half is a crossing. The record is one crossing's sign alone, the
    /// edge's one piece or beside a second. Red where an end's reading goes
    /// on the record, or a second crossing does.
    #[test]
    fn a_box_that_halves_its_end_piece_records_what_its_member_does() {
        struct Reach<T: geom_core::Real>(Lever<T>);
        impl<T: geom_core::Real> crate::ReadAbove<T> for Reach<T> {
            fn above(&self) -> Option<Lever<T>> {
                Some(self.0)
            }
        }
        fn read<T: Decide + Debug>(
            slope: f64,
            turned: T,
            beside: bool,
        ) -> Vec<(geom_core::Predicate, Sign)> {
            let lever = |x: f64| geom_core::test_support::fixture_lever(c::<T>(x));
            let above = Reach(lever(4.0));
            let arms = ContactArms {
                crossing: LazyArm::known(lever(1.0)),
                touching: crate::ReachBounds::lazy(lever(1.0), &above),
            };
            let one = || vec![Bern::constant(T::one())];
            let q = [c(slope), T::one(), turned, T::one()];
            let quartic = q.iter().enumerate().map(|(j, &q)| {
                q * geom_core::spline::pieces::binomial_at::<T>(3, j)
                    / geom_core::spline::pieces::binomial_at::<T>(4, j + 1)
            });
            let form = core::iter::once(T::zero()).chain(quartic).collect();
            let piece = |origin: u32, from: f64, form: Vec<T>| {
                let map = ParamMap::Affine(T::one(), c(from));
                Piece::first(
                    origin,
                    map,
                    Bern::of(form),
                    (one(), one()),
                    Regular::ByConstruction,
                )
            };
            let mut cover = vec![piece(0, 0.0, form)];
            if beside {
                cover.push(piece(1, 1.0, vec![c(0.01)]));
            }
            let bracket = geom_core::k_stats::Bracket::open();
            let got = decide_cover(cover, arms, None, band());
            let log = bracket.finish();
            assert!(
                matches!(
                    got,
                    Ok(Contact::Crossing(Crossed {
                        sign: NonzeroSign::Positive,
                        ..
                    }))
                ),
                "{}: {got:?}",
                T::NAME
            );
            assert!(log.escalations.is_empty(), "{}: {log:?}", T::NAME);
            log.verdicts.iter().map(|v| (v.predicate, v.sign)).collect()
        }
        let closing = [(ContactRead::Crossing.erased(), Sign::Positive)];
        for slope in [1.5 * band().escalate(), 0.1] {
            for beside in [false, true] {
                assert_eq!(read(slope, 0.2, beside), closing, "{slope}, {beside}");
                for (lo, hi) in [(0.2, 0.2), (0.1, 0.2), (-0.2, 0.2)] {
                    let turned = Interval::from_bounds(lo, hi);
                    let got = read(slope, turned, beside);
                    assert_eq!(got, closing, "{slope}, {beside}, [{lo}, {hi}]");
                }
            }
        }
    }

    /// **Where a box is a crease, or touches, each of its members does, and
    /// records alike**,
    /// over drawn covers of one or two pieces whose norms vary, a lone piece
    /// over a cone's ruling or over none. Each sine is of one sign but for a
    /// rare coefficient, an end of the edge zero or about the band, and the
    /// members lie anywhere in the box, which is read first; one in three is
    /// about the band throughout, and mostly touches. Five fixed
    /// covers go before them: one closing at an end and one that touches, each
    /// along a ruling too, and
    /// one of five pieces, the first four short of the band in the box, whose
    /// members part past it at the first piece or later. Red where a stretch
    /// short of the band is recorded beside the crossing, where a crease
    /// is asked of what lies before its first piece past the band, and where a
    /// touch's record says which factor decided it.
    #[test]
    fn a_box_and_its_member_that_cross_record_alike_over_rulings_and_norms() {
        struct Drawn {
            pieces: Vec<Vec<(f64, f64)>>,
            apex: Option<End>,
            norm: [f64; 2],
            arm: f64,
            reach: f64,
        }
        struct Reach<T: geom_core::Real>(Lever<T>);
        impl<T: geom_core::Real> crate::ReadAbove<T> for Reach<T> {
            fn above(&self) -> Option<Lever<T>> {
                Some(self.0)
            }
        }
        // The crossing's sign, or none for a touch, and what was recorded of
        // it; `None` where the cover reads neither or leaves a decision open.
        type Said = (Option<NonzeroSign>, Vec<(geom_core::Predicate, Sign)>);
        fn read<T: Decide>(d: &Drawn, mut at: impl FnMut((f64, f64)) -> T) -> Option<Said> {
            let lever = |x: f64| geom_core::test_support::fixture_lever(c::<T>(x));
            let above = Reach(lever(d.reach));
            let arms = ContactArms {
                crossing: LazyArm::known(lever(d.arm)),
                touching: crate::ReachBounds::lazy(lever(d.arm), &above),
            };
            let mut cover = Vec::new();
            for (k, form) in (0_u32..).zip(&d.pieces) {
                let mut piece = Piece::first(
                    k,
                    ParamMap::Affine(T::one(), c(f64::from(k))),
                    Bern::of(form.iter().map(|&x| at(x))),
                    (
                        vec![Bern::line(c(d.norm[0]), c(d.norm[1]))],
                        vec![Bern::constant(T::one())],
                    ),
                    Regular::ByConstruction,
                );
                piece.rulings.extend(d.apex.map(|end| {
                    let (a, b) = match end {
                        End::Start => (T::zero(), T::one()),
                        End::Finish => (T::one(), T::zero()),
                    };
                    Ruling {
                        scale: Bern::line(a, b),
                        arm: lever(d.arm),
                    }
                }));
                cover.push(piece);
            }
            let planes = [floor::<T>(), floor::<T>()];
            let carrier = line::<T>([0.0; 3], [1.0, 0.0, 0.0]);
            let faces = AlongFaces {
                faces: [&planes[0], &planes[1]],
                carrier: &carrier,
                span: (T::zero(), c(d.pieces.len() as f64)),
            };
            let bracket = geom_core::k_stats::Bracket::open();
            let got = decide_cover(cover, arms, Some(faces), band());
            let log = bracket.finish();
            let crossed = match got {
                Ok(Contact::Crossing(crossed)) => Some(crossed.sign),
                Ok(Contact::Touching) => None,
                _ => return None,
            };
            log.escalations.is_empty().then(|| {
                let said = log.verdicts.iter().map(|v| (v.predicate, v.sign));
                (crossed, said.collect())
            })
        }
        // One that closes at its start, and one along a cone's ruling, which
        // closes at its apex: the box and its member both cross.
        for apex in [None, Some(End::Start)] {
            let start = if apex.is_some() {
                (0.9, 1.0)
            } else {
                (0.0, 0.0)
            };
            let d = Drawn {
                pieces: vec![vec![start, (0.8, 1.0), (0.9, 1.1)]],
                apex,
                norm: [1.0, 0.7],
                arm: 0.8,
                reach: 2.0,
            };
            let whole = read(&d, |(lo, hi)| Interval::from_bounds(lo, hi));
            let member = read(&d, |(lo, hi)| 0.5 * (lo + hi));
            assert!(whole.is_some(), "apex {apex:?}: the box does not cross");
            assert_eq!(whole, member, "apex {apex:?}");
        }
        let e = band().zero();
        let h = (8.0 * e, 15.0 * e);
        let at = |x: f64| (x * e, x * e);
        let five = Drawn {
            pieces: vec![
                vec![at(0.0), h],
                vec![h, h],
                vec![h, at(5.0)],
                vec![at(5.0), at(100.0)],
                vec![at(100.0), at(100.0)],
            ],
            apex: None,
            norm: [1.0, 1.0],
            arm: 1.0,
            reach: 1.0,
        };
        let whole = read(&five, |(lo, hi)| Interval::from_bounds(lo, hi));
        assert!(whole.is_some(), "the five pieces' box is no crease");
        for h in [8.0, 9.0, 11.0, 13.0, 15.0] {
            let member = read(&five, |(lo, hi)| if lo < hi { h * e } else { lo });
            assert_eq!(whole, member, "the five pieces at h = {h}");
        }
        // One that touches along no ruling, and one along a cone's.
        for apex in [None, Some(End::Start)] {
            let small = |k: f64| (0.0, k * band().zero());
            let d = Drawn {
                pieces: vec![vec![small(0.1), small(0.2), small(0.1)]],
                apex,
                norm: [1.0, 0.7],
                arm: 0.8,
                reach: 1.0,
            };
            let whole = read(&d, |(lo, hi)| Interval::from_bounds(lo, hi));
            let member = read(&d, |(lo, hi)| 0.5 * (lo + hi));
            let touches = whole.as_ref().is_some_and(|read| read.0.is_none());
            assert!(touches, "apex {apex:?}: the box does not touch: {whole:?}");
            assert_eq!(whole, member, "apex {apex:?}");
        }
        let mut rng = test_utils::fuzz::start("contact-box-and-member");
        let (zero, escalate) = (band().zero(), band().escalate());
        let mut alike = [0; 2];
        for _ in 0..test_utils::fuzz::scaled(750) {
            let about_the_band = (rng.below(3) == 0).then_some(2.0 * zero);
            let apex = [None, Some(End::Start), Some(End::Finish)][rng.below(3)];
            let count = if apex.is_some() { 1 } else { 1 + rng.below(2) };
            let near = [rng.below(3) > 0, rng.below(3) == 0];
            let flip = [1.0, -1.0][rng.below(2)];
            let mut pieces = Vec::new();
            for k in 0..count {
                let n = 1 + rng.below(6);
                let mut b: Vec<f64> = (0..=n)
                    .map(|_| {
                        let lean = if rng.below(20) == 0 { -0.3 } else { 1.0 };
                        let size = if rng.below(5) == 0 {
                            10.0 * escalate
                        } else {
                            1.0
                        };
                        about_the_band.unwrap_or(lean * size) * rng.range(0.2, 1.2)
                    })
                    .collect();
                let ends = [near[0] && k == 0, near[1] && k + 1 == count];
                for (end, i, j) in [(ends[0], 0, 1), (ends[1], n, n - 1)] {
                    if end {
                        b[i] = [0.0, zero, 2.0 * escalate][rng.below(3)] * rng.unit();
                        if n > 1 {
                            b[j] = [0.0, 1.5 * zero, 4.0 * escalate][rng.below(3)] * rng.unit();
                        }
                    }
                }
                let boxed = b.iter().map(|&x| {
                    let u = rng.unit();
                    let w = [0.0, 0.6 * x.abs() * u, 0.3 * x.abs(), zero * u][rng.below(4)];
                    (flip * x - w, flip * x + w)
                });
                pieces.push(boxed.collect());
            }
            let arm = rng.range(0.3, 1.3);
            let d = Drawn {
                pieces,
                apex,
                norm: [rng.range(0.3, 1.3), rng.range(0.3, 1.3)],
                arm,
                reach: arm * rng.range(1.0, 6.0),
            };
            let whole = read(&d, |(lo, hi)| Interval::from_bounds(lo, hi));
            if whole.is_none() {
                continue;
            }
            alike[usize::from(whole.as_ref().is_some_and(|said| said.0.is_none()))] += 1;
            for _ in 0..4 {
                let member = read(&d, |(lo, hi)| [lo, hi, 0.5 * (lo + hi)][rng.below(3)]);
                assert_eq!(
                    whole,
                    member,
                    "{:?}, apex {:?}, norm {:?}; {}",
                    d.pieces,
                    d.apex,
                    d.norm,
                    test_utils::fuzz::replay()
                );
            }
        }
        assert!(
            alike.iter().all(|&n| n > 0),
            "creases and touches: {alike:?}"
        );
    }

    /// **A crease that closes at its second order logs its answer alone.**
    /// A wall leaning up from the floor as `u²`, so its slope at the start is
    /// conceded, beside one leaning as `u`, over a point and a box: one
    /// crossing decided off zero, alike at both, and no escalation. Red where
    /// an end's reading goes on the record.
    #[test]
    fn a_crease_closing_at_its_second_order_logs_no_escalation() {
        fn case<T: Decide + Debug>(tip: T) {
            let ends = (T::zero(), T::one());
            for middle in [0.5, 0.0] {
                let net = |y: f64, z: [T; 3]| {
                    let at = |(&x, z): (&f64, T)| Point3::new(c(x), c(y), z);
                    [0.0, 0.5, 1.0].iter().zip(z).map(at).collect::<Vec<_>>()
                };
                let near = net(0.0, [T::zero(); 3]);
                let far = net(1.0, [T::zero(), tip * c(middle), tip]);
                let control = near.into_iter().zip(far).flat_map(|(a, b)| [a, b]);
                let wall = Surface::Nurbs(std::sync::Arc::new(
                    geom::NurbsSurface::new(
                        bezier(3),
                        bezier(2),
                        control.collect(),
                        vec![T::one(); 6],
                    )
                    .unwrap(),
                ));
                let bracket = geom_core::k_stats::Bracket::open();
                let along = line([0.0; 3], [1.0, 0.0, 0.0]);
                let got = read_images([&wall, &floor()], &along, |_| {
                    crate::Pcurve::iso_row(T::zero(), ends, ends)
                });
                let log = bracket.finish();
                let got = got.expect("a row against a plane");
                assert!(crossing(&got), "{}: {got:?}", T::NAME);
                assert!(log.escalations.is_empty(), "{}: {log:?}", T::NAME);
                let said: Vec<_> = log
                    .verdicts
                    .iter()
                    .filter(|v| {
                        [ContactRead::Touch, ContactRead::Crossing]
                            .iter()
                            .any(|name| v.predicate == name.erased())
                    })
                    .map(|v| (v.predicate, v.sign))
                    .collect();
                let answer = [(ContactRead::Crossing.erased(), Sign::Positive)];
                assert_eq!(said, answer, "{}", T::NAME);
            }
        }
        case::<f64>(1.0);
        case::<Interval>(c(1.0));
        case::<Interval>(Interval::from_bounds(0.99, 1.01));
    }

    /// **A spline carrier between two analytic faces reads crossings, span
    /// by span, and no touch.** A quadratic along the `x` axis whose speed
    /// jumps at a double knot. A plane leaning off the floor crosses it on
    /// both spans, the knot a cut. A second floor touches along it wherever
    /// it runs. A cylinder resting on the floor touches along it too, which
    /// a fit does not prove, and a span between two others that stays at one
    /// point has no tangent but its rounding's:
    /// both are left to the turn bound.
    /// Red where the spline carrier is not read, where a curved face's
    /// touch is taken or two planes' is not, and where a span with no
    /// tangent reads one.
    #[test]
    fn a_spline_carrier_reads_crossings_and_two_planes_touch() {
        fn cases<T: Decide + Debug>() {
            let halved = [0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0];
            let xs = [0.0, 0.3, 0.6, 0.7, 1.0].map(|x| [x, 0.0, 0.0]);
            let carrier = spline::<T>(&halved, 2, &xs);
            let leaning = plane([0.0; 3], [0.0, 0.6, 0.8]);
            let got = read_spline([&leaning, &floor()], &carrier);
            assert!(
                got.as_ref().is_some_and(crossing),
                "{}: leaning: {got:?}",
                T::NAME
            );
            let got = read_spline([&floor(), &floor()], &carrier);
            assert!(
                got.as_ref().is_some_and(touching),
                "{}: one plane twice: {got:?}",
                T::NAME
            );
            let resting = cylinder([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], 1.0);
            let got = read_spline([&resting, &floor()], &carrier);
            assert!(got.is_none(), "{}: a touch: {got:?}", T::NAME);
            // The carrier runs along a ruling of the cylinder, so it is on it.
            // One record is one surface at every scalar; two alike are shown
            // one by their values, which a dual does not show.
            let got = read_spline([&resting, &resting], &carrier);
            assert!(
                got.as_ref().is_some_and(touching),
                "{}: one cylinder twice: {got:?}",
                T::NAME
            );
            let got = read_spline([&resting, &resting.clone()], &carrier);
            assert_eq!(
                got.as_ref().is_some_and(touching),
                T::NAME != geom_core::Dual64::NAME,
                "{}: two cylinders alike: {got:?}",
                T::NAME
            );
            // The middle span's points one point, its weights not: its
            // derivative is rounding.
            let still = [0.0, 0.3, 0.7, 0.7, 0.7, 0.8, 1.0].map(|x| p([x, 0.0, 0.0]));
            let third = [0.0, 0.0, 0.0, 0.3, 0.3, 0.6, 0.6, 1.0, 1.0, 1.0];
            for middle in [0.3, 0.9, 1.1] {
                let weights = [1.0, 1.0, 0.1, middle, 0.7, 1.0, 1.0].map(c);
                let curve = geom::NurbsCurve3::new(
                    knots(third.to_vec(), 2),
                    still.to_vec(),
                    weights.to_vec(),
                );
                let carrier = Curve3::Nurbs(std::sync::Arc::new(curve.unwrap()));
                let got = read_spline([&leaning, &floor()], &carrier);
                assert!(got.is_none(), "{}: a span standing still: {got:?}", T::NAME);
            }
        }
        cases::<f64>();
        cases::<Interval>();
        cases::<geom_core::Dual64>();
    }

    /// A torus and the plane tangent to it at its saddle `(1, 0, 0)`, which
    /// meet in a figure eight through it.
    fn eight<T: Decide>() -> [Surface<T>; 2] {
        [
            torus([0.0; 3], 2.0, 1.0),
            plane([1.0, 0.0, 0.0], [1.0, 0.0, 0.0]),
        ]
    }

    /// The figure eight's branch through the saddle at `y`.
    fn on_eight(y: f64) -> [f64; 3] {
        let rho = (1.0 + y * y).sqrt();
        [1.0, y, y * ((3.0 - rho) / (1.0 + rho)).sqrt()]
    }

    /// **A crease along a spline carrier may close at an end**, whichever way
    /// the carrier runs: a torus and its tangent plane along their figure
    /// eight, from the saddle out and back to it. Red where a knot span of
    /// the carrier that comes short of the band leaves the edge unread.
    #[test]
    fn a_crease_along_a_spline_carrier_may_close_at_an_end() {
        fn cases<T: Decide + Debug>() {
            let [ring, flat] = eight::<T>();
            let count = 256_u32;
            let at = |k: u32| f64::from(k) / f64::from(count);
            let knots: Vec<f64> = [0.0]
                .into_iter()
                .chain((0..=count).map(at))
                .chain([1.0])
                .collect();
            for back in [false, true] {
                let mut points: Vec<_> = (0..=count).map(|k| on_eight(0.5 * at(k))).collect();
                if back {
                    points.reverse();
                }
                let got = read_spline([&ring, &flat], &spline::<T>(&knots, 1, &points));
                assert!(
                    matches!(
                        got,
                        Some(Ok(Contact::Crossing(Crossed { short: true, .. })))
                    ),
                    "{}: back {back}: {got:?}",
                    T::NAME
                );
            }
        }
        cases::<f64>();
        cases::<Interval>();
    }

    /// **A spline carrier's knot span is read however short it is in the
    /// parameter**: two chords of the figure eight, one each side of the
    /// saddle, where the sine changes sign. The knot between them at a
    /// half, and at half the band from either end of the parameter, half a
    /// metre of the edge in space each time: no one crossing. Red where a
    /// span's place is read off the parameter.
    #[test]
    fn a_spline_carriers_span_short_in_the_parameter_is_read() {
        fn cases<T: Decide + Debug>() {
            let [ring, flat] = eight::<T>();
            let chords = [-0.5, 0.0, 0.5].map(on_eight);
            let short = 0.5 * band().zero();
            for knot in [0.5, short, 1.0 - short] {
                let carrier = spline::<T>(&[0.0, 0.0, knot, 1.0, 1.0], 1, &chords);
                let got = read_spline([&ring, &flat], &carrier);
                assert!(
                    matches!(got, Some(Ok(Contact::Mixed { .. } | Contact::Crossings))),
                    "{}: knot {knot:e}: {got:?}",
                    T::NAME
                );
            }
        }
        cases::<f64>();
        cases::<Interval>();
    }

    /// **A cone along a spline carrier levers each piece at its own
    /// parallel radius.** A cubic running from one metre off a cone's
    /// axis to a hundredth: the whole piece's arm is at most the near
    /// end's radius, and its far half's is over ten times that. Red where
    /// a piece reads the whole carrier's radius.
    #[test]
    fn a_cone_along_a_spline_carrier_levers_each_piece_at_its_own_radius() {
        let xs = [1.0, 0.67, 0.34, 0.01].map(|x| [x, 0.0, x]);
        let knots = [0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
        let carrier = spline::<f64>(&knots, 3, &xs);
        let faces = [
            &cone([0.0; 3], core::f64::consts::FRAC_PI_4),
            &plane([0.0; 3], [0.0, 1.0, 0.0]),
        ];
        let cover = conic_first_cut(faces, &carrier, (0.0, 1.0), Asked::Contact, band())
            .unwrap()
            .unwrap();
        let along = AlongFaces {
            faces,
            carrier: &carrier,
            span: (0.0, 1.0),
        };
        let arm = |piece: &Piece<f64>| along.over(piece).unwrap().0.unwrap().length();
        let [whole] = cover.as_slice() else {
            panic!("one knot span, one piece: {}", cover.len())
        };
        let [far, near] = whole.halves(true);
        assert!(arm(whole) <= 0.011, "whole: {}", arm(whole));
        assert!(arm(&near) <= 0.011, "near: {}", arm(&near));
        assert!(arm(&far) > 0.11, "far: {}", arm(&far));
    }

    /// **A ruling's arm is held at its end farther from the apex, at a
    /// dual as at a point**, whichever end that is. Red where the farther
    /// end is told by comparing the whole scalar, which a dual never
    /// answers.
    #[test]
    fn a_rulings_arm_is_its_farther_ends_at_every_scalar() {
        fn cases<T: Decide + Debug>() {
            let half = core::f64::consts::FRAC_PI_4;
            let r = core::f64::consts::FRAC_1_SQRT_2;
            // Down the ruling from `(r, 0, r)` to the apex.
            let carrier = line::<T>([r, 0.0, r], [-r, 0.0, -r]);
            let got = read(
                [&cone([0.0; 3], half), &plane([0.0; 3], [0.0, 1.0, 0.0])],
                &carrier,
                (0.0, 1.0),
            );
            assert!(crossing(&got), "{}: {got:?}", T::NAME);
        }
        cases::<f64>();
        cases::<Interval>();
        cases::<geom_core::Dual64>();
    }

    /// [`over_box`] about 1.
    fn over_one<R>(width: f64, f: impl FnOnce(geom_core::Sym<Interval>) -> R) -> R {
        over_box(1.0, width, f)
    }

    /// `f` in a symbolic session holding one parameter, `at` give or take
    /// `width`.
    fn over_box<R>(at: f64, width: f64, f: impl FnOnce(geom_core::Sym<Interval>) -> R) -> R {
        let budget = geom_core::SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        let (lo, hi) = (at - width, at + width);
        let run = || {
            let symbol = geom_core::ParamSymbol::new(1);
            f(geom_core::Sym::param_over(
                symbol,
                Interval::from_bounds(lo, hi),
                lo,
                hi,
            ))
        };
        geom_core::sym::with_session(budget, run).0
    }

    /// **A touch is asked of the identity test only where nothing cheaper
    /// decides it.** A cylinder meets its tangent plane along a ruling, its
    /// radius a parameter's square. At a point its numbers read the touch;
    /// over a narrow box they straddle and the expression's first-order
    /// enclosure reads it; over a wide one that straddles too and the test
    /// proves it.
    /// Red at the first two where the margin is decided as a value, and at
    /// the last where an undecided bound is not asked.
    #[test]
    fn a_touch_asks_for_a_proof_only_where_nothing_cheaper_decides() {
        for (width, proven) in [(0.0, false), (1e-6, false), (1e-2, true)] {
            over_one(width, |root| {
                let r = root * root;
                let at = Point3::new(r * c(0.6), r * c(0.8), c(0.0));
                let cylinder = Surface::Cylinder {
                    frame: frame([0.0; 3], [0.0, 0.0, 1.0]),
                    radius: geom::Radius::fixture(r, Tol::witness()),
                };
                let tangent = Surface::Plane {
                    frame: geom::Frame::new(at, v([0.6, 0.8, 0.0]), v([0.0, 0.0, 1.0])),
                };
                let ruling = Curve3::line(at, geom_core::UnitVec3::along(v([0.0, 0.0, 1.0])));
                let (got, decisions) = geom_core::sym::revalue::record(|| {
                    read([&tangent, &cylinder], &ruling, (0.0, 1.0))
                });
                assert!(touching(&got), "{width}: {got:?}");
                let any = decisions.iter().any(|d| d.proven);
                assert_eq!(any, proven, "{width}: a proof was asked for");
            });
        }
    }

    type Boxed = geom_core::Sym<Interval>;

    /// A torus on a cone along their contact circle, as a fillet of tube
    /// radius `r` meets the cone, its place moving with the radius; `read`
    /// the cone's sine and cosine as the torus is placed by.
    fn fillet(
        r: Boxed,
        read: impl Fn(geom::ConeSlope<Boxed>) -> (Boxed, Boxed),
    ) -> ([Surface<Boxed>; 2], Curve3<Boxed>) {
        let slope = geom::ConeSlope::fixture(c::<Boxed>(0.75));
        let (sin, cos) = read(slope);
        let along = r * c(0.3);
        let (x, z) = (
            c::<Boxed>(0.75) + along * sin,
            c::<Boxed>(1.0) + along * cos,
        );
        let up = |z| {
            let o = Point3::new(c(0.0), c(0.0), z);
            geom::Frame::new(o, v([0.0, 0.0, 1.0]), v([1.0, 0.0, 0.0]))
        };
        let torus = Surface::Torus {
            frame: up(z + r * sin),
            ring: geom::RingTorus::fixture(x - r * cos, r, Tol::witness()),
        };
        let cone = Surface::Cone(geom::Cone::at_apex(up(c(0.0)), slope));
        let rim = Curve3::circle(
            Point3::new(c(0.0), c(0.0), z),
            v([0.0, 0.0, 1.0]),
            geom_core::Size::fixture(x),
            v([1.0, 0.0, 0.0]),
        );
        ([torus, cone], rim)
    }

    /// What `read` made of the contact, and how often it asked the read door.
    fn asks<R>(read: impl FnOnce() -> R) -> (R, u64) {
        let got = read();
        (got, geom_core::sym::read_counts().unwrap().asks)
    }

    /// **A fillet's contact with a cone is a touch over a box of any width
    /// on its radius**: past the width its first-order enclosure reads it
    /// at, it is proved, by the one question of the whole edge. Red where
    /// the tier is asked of the bound instead: by its cost, the asks held
    /// to one a cut.
    #[test]
    fn a_fillets_touch_on_a_cone_is_proved_over_a_box_of_any_width() {
        for (width, proven) in [(0.0, false), (1e-5, false), (1e-4, true), (1e-2, true)] {
            over_box(0.1, width, |radius| {
                let ([torus, cone], rim) = fillet(radius, |slope| slope.sin_cos());
                let ((got, decisions), asked) = asks(|| {
                    geom_core::sym::revalue::record(|| read([&torus, &cone], &rim, (0.1, 6.2)))
                });
                assert!(touching(&got), "{width}: {got:?}");
                assert_eq!(decisions.iter().any(|d| d.proven), proven, "{width}");
                assert!(
                    asked <= 4 * u64::from(CONIC_PIECES),
                    "{width}: {asked} asks"
                );
            });
        }
    }

    /// **A touch's identity is of the levered margin**: a form that is zero,
    /// its bound wide with the box, touches at an arm of 2 whose bounds are
    /// one or two. Red where the lever is applied to what the identity was
    /// minted on, which is then read by its number alone.
    #[test]
    fn a_touch_at_an_arm_is_proved_on_the_levered_margin() {
        over_box(0.0, 1e-2, |k| {
            let arm = |x: f64| geom_core::test_support::fixture_lever(c::<Boxed>(x));
            for reach in [
                crate::ReachBounds::exact(arm(2.0)),
                crate::ReachBounds::exact(arm(3.0)).folded(arm(2.0)),
            ] {
                let zero = |free: &dyn Fn(Boxed) -> Boxed| {
                    let t = free(c(0.5));
                    t * k - k * t
                };
                assert_eq!(
                    touch(k.abs(), Some(&zero), reach, band()),
                    Ok(Magnitude::Zero)
                );
                assert!(touch(k.abs(), None, reach, band()).is_err(), "the control");
            }
        });
    }

    /// **A touch records its answer and not how it was reached**, over drawn
    /// boxes and members of each. A sine that is zero as a form is wider over
    /// the box than any bound reads from some width on, and is then proved
    /// where the member's own is read; one about the band's edges has no
    /// proof. The reach has a cover or none, and an arm folded in or none,
    /// shorter than the points, longer, or about as long; the lengths move
    /// with the parameter, so whether the arm binds can be open over the box.
    /// Where a box and its member both decide, they answer and record alike;
    /// where one does not, it leaves one escalation, whose margin and finality
    /// are those it hands back. One fixed pose goes first for each way: a zero
    /// by its form, one whose arm's weighing is open over the box, and a reach
    /// whose bounds disagree. Red where the bound or the identity is recorded
    /// as itself, where what bounds the reach is, and where the weighing's
    /// escalation stays.
    #[test]
    fn a_touch_records_its_answer_alone_over_a_box_as_at_its_member() {
        /// Each length at the parameter's 1, and how fast it moves with it.
        #[derive(Clone, Copy, Debug)]
        struct Drawn {
            size: f64,
            points: (f64, f64),
            arm: Option<(f64, f64)>,
            cover: Option<(f64, f64)>,
        }
        struct Reach<T: geom_core::Real>(Option<Lever<T>>);
        impl<T: geom_core::Real> crate::ReadAbove<T> for Reach<T> {
            fn above(&self) -> Option<Lever<T>> {
                self.0
            }
        }
        fn read<T: Decide + Debug>(d: &Drawn, r: T) -> Result<Magnitude, Indeterminate> {
            let lever = |(at, moves): (f64, f64)| {
                geom_core::test_support::fixture_lever(c::<T>(at) + c::<T>(moves) * (r - T::one()))
            };
            let cover = Reach(d.cover.map(lever));
            let mut reach = crate::ReachBounds::lazy(lever(d.points), &cover);
            if let Some(arm) = d.arm {
                reach = reach.folded(lever(arm));
            }
            let form = || r * c(0.1) + r * c(0.2) - r * c(0.3);
            let zero = |free: &dyn Fn(T) -> T| free(c(0.5)) * form();
            let sine = (form() + r * c(d.size)).abs();
            let identity = (d.size == 0.0).then_some(&zero as Identity<'_, T>);
            let bracket = geom_core::k_stats::Bracket::open();
            let got = touch(sine, identity, reach, band());
            let log = bracket.finish();
            let said: Vec<_> = (log.verdicts.iter().map(|v| (v.predicate, v.sign))).collect();
            let left: Vec<_> = (log.escalations.iter())
                .map(|e| (e.predicate(), e.source.margin, e.source.terminal_sliver))
                .collect();
            let touch = ContactRead::Touch.erased();
            let at = format!("{} {d:?}", T::NAME);
            match got {
                Ok(read) => {
                    assert_eq!(said, [(touch, said_of(read))], "{at}");
                    assert!(left.is_empty(), "{at}: {left:?}");
                }
                Err(cause) => {
                    assert!(said.is_empty(), "{at}: {said:?}");
                    let one = [(touch, cause.margin, cause.terminal_sliver)];
                    assert_eq!(left, one, "{at}");
                }
            }
            got
        }
        let proved = Drawn {
            size: 0.0,
            points: (1.0, 0.0),
            arm: None,
            cover: Some((2.0, 0.0)),
        };
        // Within a box's width of the points, and at the member an arm past them.
        let weighed = Drawn {
            arm: Some((1.0, 1.0)),
            ..proved
        };
        for d in [proved, weighed] {
            assert_eq!(read(&d, 1.0003), Ok(Magnitude::Zero), "{d:?}");
            let boxed = over_one(1e-2, |r| read(&d, r));
            assert_eq!(boxed, Ok(Magnitude::Zero), "{d:?}");
        }
        let straddles = Drawn {
            size: 0.5 * band().zero(),
            cover: Some((1e3, 0.0)),
            ..proved
        };
        for got in [
            read(&straddles, 1.0),
            over_one(1e-2, |r| read(&straddles, r)),
        ] {
            let name = got.expect_err("the two bounds disagree").predicate;
            assert_eq!(name, ContactRead::TouchStraddle.erased());
        }
        let mut rng = test_utils::fuzz::start("touch-box-and-member");
        for _ in 0..test_utils::fuzz::scaled(500) {
            let width = [0.0, 10.0_f64.powf(rng.range(-12.0, -1.0))][rng.below(2)];
            let points = rng.range(0.3, 3.0);
            let mut moves = || [0.0, 0.2, 1.0][rng.below(3)] * rng.range(-1.0, 1.0);
            let (fast, arms) = (moves(), moves());
            let arm = match rng.below(4) {
                0 | 1 => None,
                2 => Some(points + width * rng.range(-1.0, 1.0)),
                _ => Some(points * rng.range(0.2, 5.0)),
            };
            let far = points * rng.range(1.0, 6.0) + width;
            let size = [0.0, 0.0, band().zero(), band().escalate()][rng.below(4)];
            let d = Drawn {
                size: size * rng.range(0.1, 4.0),
                points: (points, fast),
                arm: arm.map(|arm| (arm, arms)),
                cover: [None, Some((far, 0.0))][rng.below(2)],
            };
            let boxed = over_one(width, |r| read(&d, r));
            for at in [-1.0, 1.0, rng.range(-1.0, 1.0)] {
                let member = read(&d, 1.0 + width * at);
                if let (Ok(member), Ok(boxed)) = (member, boxed) {
                    let replay = test_utils::fuzz::replay();
                    assert_eq!(member, boxed, "{d:?}, width {width}, at {at}; {replay}");
                }
            }
        }
    }

    /// **Only a bound left open asks its identity**, which is a walk of the
    /// form: one past the band, near it or far, asks none, nor does one
    /// within it. Red where a pair that misses asks one.
    #[test]
    fn only_a_bound_left_open_asks_its_identity() {
        for (size, asked) in [
            (1.5 * band().escalate(), 0),
            (1e-3, 0),
            (1.0, 0),
            (0.1 * band().zero(), 0),
            (0.5 * (band().zero() + band().escalate()), 1),
        ] {
            let walks = core::cell::Cell::new(0);
            over_one(0.0, |r| {
                let identity = |_: &dyn Fn(Boxed) -> Boxed| {
                    walks.set(walks.get() + 1);
                    r
                };
                let arm = |x: f64| geom_core::test_support::fixture_lever(c::<Boxed>(x));
                let reach = crate::ReachBounds::exact(arm(1.0));
                let _read = touch((r * c(size)).abs(), Some(&identity), reach, band());
            });
            assert_eq!(walks.get(), asked, "{size}");
        }
    }

    /// **An identity that proves nothing leaves the bound's own refusal**: the
    /// one that the touch leaves with no identity to ask, on the margin at
    /// the reach's bound from below. Red where the identity's is handed back,
    /// whose margin is at the bound from above.
    #[test]
    fn an_identity_that_proves_nothing_leaves_the_bounds_refusal() {
        struct Twice;
        impl crate::ReadAbove<Boxed> for Twice {
            fn above(&self) -> Option<Lever<Boxed>> {
                Some(geom_core::test_support::fixture_lever(c(2.0)))
            }
        }
        for width in [0.0, 1e-3] {
            let refusal = |asks: bool| {
                over_one(width, |r| {
                    let off = |_: &dyn Fn(Boxed) -> Boxed| r;
                    let one = geom_core::test_support::fixture_lever(c::<Boxed>(1.0));
                    let reach = crate::ReachBounds::lazy(one, &Twice);
                    let sine = (r * c(3.0 * band().zero())).abs();
                    touch(
                        sine,
                        asks.then_some(&off as Identity<'_, Boxed>),
                        reach,
                        band(),
                    )
                    .expect_err("a bound in the band")
                })
            };
            assert_eq!(refusal(true), refusal(false), "width {width}");
        }
    }

    /// **A pair tangent only to within rounding is no identity**: the torus
    /// placed by the sine and cosine 0.6 and 0.8 as `f64`s, whose squares do
    /// not sum to one. Over a box its enclosure reads, it touches within
    /// the band; over a wider one it is left undecided, and soon: no piece
    /// is halved that no halving reads. Red at the last bound where the
    /// cover halves on, over a thousand asks more.
    #[test]
    fn a_touch_that_is_no_identity_is_left_undecided_over_a_wide_box() {
        for (width, touches) in [(1e-5, true), (1e-4, false), (1e-2, false)] {
            over_box(0.1, width, |radius| {
                let ([torus, cone], rim) = fillet(radius, |_| (c(0.6), c(0.8)));
                let (got, asked) = asks(|| read([&torus, &cone], &rim, (0.1, 6.2)));
                assert_eq!(touching(&got), touches, "{width}: {got:?}");
                assert_eq!(got.is_err(), !touches, "{width}: {got:?}");
                assert!(
                    asked <= 64 * u64::from(CONIC_PIECES),
                    "{width}: {asked} asks"
                );
            });
        }
    }

    /// Arms of one metre.
    fn unit_arms<T: Decide>() -> ContactArms<'static, T> {
        let arm = geom_core::test_support::fixture_lever(T::one());
        ContactArms {
            crossing: LazyArm::known(arm),
            touching: crate::ReachBounds::exact(arm),
        }
    }

    /// The contact of a one-piece cover of sine `sine` over `√down`.
    fn one_piece(sine: Vec<Boxed>, down: Vec<Boxed>) -> Result<Contact<Boxed>, Indeterminate> {
        let piece = Piece::first(
            0,
            ParamMap::Affine(c(0.0), c(1.0)),
            Bern::of(sine),
            (vec![Bern::constant(Boxed::one())], vec![Bern::of(down)]),
            Regular::ByConstruction,
        );
        decide_cover(vec![piece], unit_arms(), None, band())
    }

    /// Two planes along the hinge `y`, the second at `slope` to the first.
    fn hinged(slope: Boxed) -> [Surface<Boxed>; 2] {
        let long = (Boxed::one() + slope * slope).sqrt();
        let normal = Vec3::new(-slope / long, c(0.0), c::<Boxed>(1.0) / long);
        let o = Point3::new(c(0.0), c(0.0), c(0.0));
        let tilted = Surface::Plane {
            frame: geom::Frame::new(o, normal, v([0.0, 1.0, 0.0])),
        };
        [floor(), tilted]
    }

    /// **A form with one sign over a box ending at zero is no touch**, by
    /// its bound and its value alike: two hinged planes by themselves and
    /// as rows, and a spline row above or below its plane, over boxes of
    /// the slope and of the height that end at 0, whose sine or height does
    /// not name the point it is read at. Red where an identity's enclosure
    /// is met with the bound it stands beside (`Decide::free_identity`),
    /// which share 0 alone.
    #[test]
    fn a_box_ending_at_a_touch_proves_none() {
        for (at, w) in [(-5e-5, 5e-5), (5e-5, 5e-5), (-5e-3, 5e-3), (0.2, 0.2)] {
            over_box(at, w, |k| {
                let [a, b] = hinged(k);
                let hinge = line([0.0; 3], [0.0, 1.0, 0.0]);
                let row = start_row();
                for pair in [[&a, &b], [&b, &a]] {
                    let got = read(pair, &hinge, (0.0, 1.0));
                    assert!(got.is_err(), "{at}±{w}: {got:?}");
                    let extent = geom_core::test_support::fixture_lever(Boxed::one());
                    let got = crate::row_contact::row_contact(
                        pair.map(|face| (face, &row)),
                        &hinge,
                        (c(0.0), c(1.0)),
                        extent,
                        band(),
                    );
                    assert!(
                        !matches!(got, Some(Ok(_))),
                        "{at}±{w}: the rows read {got:?}"
                    );
                }
                for down in [-1.0, 1.0] {
                    let control = [0.0, 0.5, 1.0]
                        .into_iter()
                        .flat_map(|x| [k, k + c(down)].map(|z| Point3::new(c(x), c(0.0), z)))
                        .collect();
                    let spans = knots(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1);
                    let wall = Surface::Nurbs(std::sync::Arc::new(
                        geom::NurbsSurface::new(spans, bezier(2), control, vec![c(1.0); 6])
                            .unwrap(),
                    ));
                    let got = contact_over(
                        [(&wall, Some(&row)), (&floor(), None)],
                        &Curve3::line(
                            Point3::new(c(0.0), c(0.0), k),
                            geom_core::UnitVec3::exact_x(),
                        ),
                        (c(0.0), c(1.0)),
                        unit_arms(),
                        band(),
                    );
                    assert!(
                        matches!(got, Some(Err(_))),
                        "{at}±{w}, {down}: an edge off its plane, {got:?}"
                    );
                }
            });
        }
    }

    /// **An end is conceded for an identity and not for a sign**: a sine
    /// `k` at its start, `k` over a box up to 0, and one after, is no closing
    /// crease, as it leans against one by more than ε at some member. Over a
    /// box from 0 no member leans against it, and it is one, with its ends
    /// unnamed. Red as [`a_box_ending_at_a_touch_proves_none`] is.
    #[test]
    fn a_box_ending_at_a_closing_end_concedes_none() {
        for at in [-0.05, 0.05] {
            over_box(at, 0.05, |k| {
                let got = one_piece(vec![k, c(1.0), c(1.0)], vec![c(1.0)]);
                assert_eq!(crossing(&got), at > 0.0, "{at}: {got:?}");
                assert_eq!(got.is_err(), at < 0.0, "{at}: {got:?}");
            });
        }
    }

    /// **The identity is asked of a free point, not of one**: a sine that
    /// is zero at the middle for every member and nowhere else is no touch.
    /// Red where the form is read at a number.
    #[test]
    fn a_sine_that_is_zero_at_one_point_is_no_touch() {
        over_box(0.0, 1e-2, |k| {
            let got = one_piece(vec![k, -k], vec![c(1.0)]);
            assert!(got.is_err(), "{got:?}");
        });
    }

    /// **A sine that is zero beside a normal that may vanish is no touch**:
    /// the norm's square over a box ending at 0, along the piece or at one
    /// end of it, and zero by an identity. Beside one that vanishes at no
    /// member, though its first cut's hull reaches 0, it is one, proved
    /// over the halves whose hulls do not. Red where the identity is asked
    /// apart from the norms, and at the last where a half is not asked.
    #[test]
    fn an_identity_beside_a_normal_that_may_vanish_is_no_touch() {
        over_box(5e-3, 5e-3, |k| {
            let zero = zero_by_identity(k);
            for (what, down, touch) in [
                ("along it", vec![k], false),
                ("at an end", vec![k, c(1.0)], false),
                ("by identity", vec![zero], false),
                ("its hull alone", vec![c(1.0), k - c(0.5), c(1.0)], true),
            ] {
                let got = one_piece(vec![zero, zero * c(2.0)], down);
                assert_eq!(touching(&got), touch, "{what}: {got:?}");
                assert_eq!(got.is_err(), !touch, "{what}: {got:?}");
            }
        });
    }

    /// **A turn between two ends the box leaves unread is found**: the
    /// sine is of the box's sign at both ends of its one piece and definite
    /// of each sign between. With one sign between, the ends leave it
    /// undecided. Red where a piece is left unhalved for its ends alone.
    #[test]
    fn a_turn_between_ends_a_box_leaves_unread_is_mixed() {
        over_box(0.0, 1e-3, |k| {
            for (sine, mixed) in [
                (vec![k, c(1.0), k, c(-1.0), k], true),
                (vec![k, c(9.0), c(-9.0), k], true),
                (vec![k, c(1.0), c(-1.0)], true),
                (vec![k, c(1.0), c(1.0), k], false),
            ] {
                let got = one_piece(sine.clone(), vec![c(1.0)]);
                assert_eq!(
                    matches!(got, Ok(Contact::Mixed { .. })),
                    mixed,
                    "{sine:?}: {got:?}"
                );
                assert_eq!(got.is_err(), !mixed, "{sine:?}: {got:?}");
            }
        });
    }

    /// **A half's coefficients are no wider than its whole's**: each is an
    /// average of them, so a box narrows as the piece does. Red where a
    /// halving takes differences, which doubles the widths at each level.
    #[test]
    fn a_half_is_no_wider_than_its_whole() {
        let wide = |b: &Bern<Interval>| {
            let of = |x: &Interval| {
                geom_core::SpanLocate::structure_ends(*x)
                    .map(|e| e.hi() - e.lo())
                    .unwrap()
            };
            b.0.iter().map(of).fold(0.0, f64::max)
        };
        let whole = Bern::of(
            (0..=10).map(|i| Interval::from_bounds(f64::from(i) - 0.5, f64::from(i) + 0.5)),
        );
        let (left, right) = whole.halves();
        for half in [left, right] {
            assert!(wide(&half) <= wide(&whole) * (1.0 + 1e-9), "{half:?}");
        }
    }

    /// **The edge's one numerator is each piece's own sine**
    /// ([`AlongFaces::sine_numerator`]): over its gradients' and tangent's
    /// lengths it is the sine the pieces of the cover read, at points along
    /// each, for every pair of analytic kinds in drawn poses along a line,
    /// a circle and an ellipse, in magnitude (the numerator is up to a
    /// positive factor per point). Red where one of the two spellings is
    /// changed alone.
    #[test]
    fn the_edges_one_numerator_is_each_pieces_sine() {
        let mut rng = test_utils::fuzz::pinned("one_numerator", 0x51e);
        let (mut points, mut worst) = (0, 0.0_f64);
        for _ in 0..2 {
            let mut some = || core::array::from_fn::<f64, 3, _>(|_| rng.range(-0.5, 0.5));
            let mut unit = || {
                let [x, y, z] = some();
                let u = Vec3::new(x, y, z).normalize();
                [u.x, u.y, u.z]
            };
            let (u1, u2, u3) = (unit(), unit(), unit());
            let (o1, o2, o3) = (some(), some(), some());
            let kinds = |o: [f64; 3], u: [f64; 3]| {
                [
                    plane::<f64>(o, u),
                    sphere(o, 0.7),
                    cylinder(o, u, 0.4),
                    Surface::Cone(geom::Cone::at_apex(
                        frame(o, u),
                        geom::ConeSlope::fixture_half_angle(0.6),
                    )),
                    Surface::Torus {
                        frame: frame(o, u),
                        ring: geom::RingTorus::fixture(1.1, 0.3, Tol::witness()),
                    },
                ]
            };
            let side = frame::<f64>(o3, u3).u_ref();
            let size = geom_core::Size::fixture;
            let carriers = [
                line(o3, u3),
                Curve3::circle(p(o3), v(u3), size(0.9), side),
                Curve3::ellipse(p(o3), v(u3), size(1.3), size(0.9), side).unwrap(),
            ];
            for a in &kinds(o1, u1) {
                for b in &kinds(o2, u2) {
                    for carrier in &carriers {
                        let conic = carrier.conic();
                        // A line is read against a cone as its ruling, which
                        // a drawn one is not.
                        if conic.is_none() && [a, b].iter().any(|f| matches!(f, Surface::Cone(_))) {
                            continue;
                        }
                        let span = if conic.is_some() {
                            (-0.7, 5.4)
                        } else {
                            (-1.0, 1.0)
                        };
                        let Some(Ok(pieces)) =
                            conic_first_cut([a, b], carrier, span, Asked::Contact, band())
                        else {
                            continue;
                        };
                        let along = AlongFaces {
                            faces: [a, b],
                            carrier,
                            span,
                        };
                        for piece in &pieces {
                            for x in [0.3, 0.77] {
                                let down: f64 = piece.down.iter().map(|d| d.at(x)).product();
                                let up: f64 = piece.up.iter().map(|u| u.at(x)).product();
                                let own = piece.sine.at(x) * (up / down).sqrt();
                                let t = piece.map.at(x);
                                let (s, h) = match conic {
                                    Some(conic) => {
                                        let s = (t / 2.0).tan();
                                        (s, conic_about(conic, 0.0, &Bern::constant(s)))
                                    }
                                    None => (t, line_piece(carrier, (t, t))),
                                };
                                let long = |g: &BVec<f64>| bvec_dot(g, g).unwrap().at(0.0).sqrt();
                                let lengths = [a, b]
                                    .map(|face| long(&gradient(face, &h).unwrap()))
                                    .iter()
                                    .product::<f64>()
                                    * long(&h.d);
                                if lengths < 1e-6 || down < 1e-12 {
                                    continue;
                                }
                                let whole = along.sine_numerator(s).unwrap() / lengths;
                                points += 1;
                                worst = worst.max((whole.abs() - own.abs()).abs());
                            }
                        }
                    }
                }
            }
        }
        assert!(points > 1000, "{points} points read");
        assert!(worst < 1e-8, "{worst:e} apart over {points} points");
    }

    /// Zero for every `size`, by an identity its interval and its first
    /// order do not see.
    fn zero_by_identity(size: Boxed) -> Boxed {
        (size + c(1.0)) * (size - c(1.0)) - (size * size - c(1.0))
    }

    /// **A crease closing at both ends of its one piece is halved to them
    /// over a wide box**: its sine is zero at each end by an identity, and
    /// off zero between. Red where a piece is left unhalved for ends that
    /// only the identity reads.
    #[test]
    fn a_crease_closing_at_both_ends_of_one_piece_is_read_over_a_wide_box() {
        over_one(1e-2, |size| {
            let zero = zero_by_identity(size);
            let one = || vec![Bern::constant(Boxed::one())];
            let piece = Piece::first(
                0,
                ParamMap::Affine(c(1.0), c(0.0)),
                Bern::of(vec![zero, size, zero]),
                (one(), one()),
                Regular::ByConstruction,
            );
            let got = decide_cover(vec![piece], unit_arms(), None, band());
            assert!(crossing(&got), "{got:?}");
        });
    }

    /// **An identity on one knot span says nothing of the next**: over a
    /// wide box, a wall flat on the floor by an identity along both its spans
    /// is a touch, and one leaning along the second past the band, by less
    /// than the box hides, is left undecided. Red where one span's proof is
    /// taken for the edge's.
    #[test]
    fn a_touch_proved_on_one_knot_span_leaves_the_next_unproved() {
        let read = |lean: f64| {
            over_one(1e-2, |size| {
                let zero = zero_by_identity(size);
                let control = [(0.0, zero), (0.5, zero), (1.0, zero + size * c(lean))]
                    .into_iter()
                    .flat_map(|(x, z)| [p([x, 0.0, 0.0]), Point3::new(c(x), c(1.0), z)])
                    .collect();
                let spans = knots(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1);
                let wall = Surface::Nurbs(std::sync::Arc::new(
                    geom::NurbsSurface::new(spans, bezier(2), control, vec![c(1.0); 6]).unwrap(),
                ));
                let row = start_row();
                let arm = geom_core::test_support::fixture_lever(Boxed::one());
                contact_over(
                    [(&wall, Some(&row)), (&floor(), None)],
                    &Curve3::line(
                        Point3::new(c(0.0), c(0.0), zero),
                        geom_core::UnitVec3::exact_x(),
                    ),
                    (c(0.0), c(1.0)),
                    ContactArms {
                        crossing: LazyArm::known(arm),
                        touching: crate::ReachBounds::exact(arm),
                    },
                    band(),
                )
                .unwrap()
            })
        };
        let (flat, leaning) = (read(0.0), read(1e-6));
        assert!(touching(&flat), "{flat:?}");
        assert!(leaning.is_err(), "{leaning:?}");
    }

    /// **Each margin of a cover is decided as what it is**: a bound over
    /// its piece, or a quantity ([`ContactRead::RowRegular`], a quotient of two
    /// bounds from above). Three walls on the floor along the `x` axis, one
    /// flat, one leaning, one leaning up from the floor at the edge's
    /// start, the reach's two bounds unequal. The instrument counts the
    /// definite bounds and walks none. Red where a site changes which door
    /// it decides through, or is read by none of the three.
    #[test]
    fn each_margin_of_a_cover_is_decided_as_what_it_is() {
        use geom_core::sym::{Asks, contradiction, revalue};
        type S = geom_core::Sym<Interval>;
        struct Twice;
        impl crate::ReadAbove<S> for Twice {
            fn above(&self) -> Option<Lever<S>> {
                Some(geom_core::test_support::fixture_lever(c(2.0)))
            }
        }
        over_one(0.0, |_| {
            let arm = geom_core::test_support::fixture_lever(S::one());
            let arms = ContactArms {
                crossing: LazyArm::known(arm),
                touching: crate::ReachBounds::lazy(arm, &Twice),
            };
            let row = crate::Pcurve::iso_row(c(0.0), (c(0.0), c(1.0)), (c(0.0), c(1.0)));
            let x_axis = geom_core::UnitVec3::along(v([1.0, 0.0, 0.0]));
            let edge = Curve3::line(p([0.0; 3]), x_axis);
            let walls = [[0.0, 0.0], [0.5, 0.5], [0.0, 1.0]].map(|[from, to]| {
                let wall = wall_of::<S>(&[&AXIS, &[[0.0, 1.0, from], [1.0, 1.0, to]]]);
                let row = held(&wall, &edge, row.clone());
                ([from, to], wall, row)
            });
            let (_, decisions) = revalue::record(|| {
                for ([from, to], wall, row) in &walls {
                    let got = contact_over(
                        [(wall, Some(row)), (&floor(), None)],
                        &edge,
                        (c(0.0), c(1.0)),
                        arms,
                        band(),
                    )
                    .unwrap();
                    let right = if *to == 0.0 {
                        touching(&got)
                    } else {
                        crossing(&got)
                    };
                    assert!(right, "{from}, {to}: {got:?}");
                }
            });
            for (name, asks) in [
                (ContactRead::Touch, Asks::HullBound),
                (ContactRead::Crossing, Asks::HullBound),
                (ContactRead::RowOnPlane, Asks::HullBound),
                (ContactRead::RowRegular, Asks::Value),
            ] {
                let mut of = decisions
                    .iter()
                    .filter(|d| d.predicate == name.erased())
                    .peekable();
                assert!(of.peek().is_some(), "{name:?}: no wall decided it");
                assert!(of.all(|d| d.asks == asks), "{name:?}: not {asks:?}");
            }
            let bounds: Vec<_> = decisions
                .into_iter()
                .filter(|d| d.asks == Asks::HullBound)
                .collect();
            let definite = bounds
                .iter()
                .filter(|d| matches!(d.sign, Some(Sign::Positive | Sign::Negative)))
                .count();
            let report = contradiction::check(&bounds).unwrap();
            assert_eq!((report.checked, report.hull_bounds), (0, definite));
        });
    }

    /// **A cover's one decision is of the most its faces part**, across a
    /// crossing and a touch alike: two walls over a row of two knot spans,
    /// one leaning more than the other, decided last at the greater margin of
    /// the two. Red where a crossing's record is its least.
    #[test]
    fn a_covers_one_decision_is_the_most_its_faces_part() {
        let within = 0.1 * band().zero();
        for (lean, name) in [(1.0, ContactRead::Crossing), (within, ContactRead::Touch)] {
            // The margin recorded on the first span, and on the second. The
            // verdict's record is the last decision: nothing follows it.
            // The two spans share the middle control point, and a touch
            // reads a span's greatest lean, so the middle point leans as
            // little as the far end does: each span then reads its own
            // value, at every ε, and not the middle point's twice, apart by
            // rounding alone.
            for lean in [
                [lean, 0.5 * lean, 0.5 * lean],
                [0.5 * lean, 0.5 * lean, lean],
            ] {
                let run = || {
                    read_on_knots::<geom_core::Sym<f64>>(
                        [0.0, 0.5, 1.0],
                        [off(1.0, [0.0; 3]), off(-1.0, lean)],
                    )
                };
                let budget = geom_core::SymBudget {
                    max_terms: 4096,
                    max_degree: 128,
                };
                let ((got, decisions), _) =
                    geom_core::sym::with_session(budget, || geom_core::sym::revalue::record(run));
                assert!(got.is_ok(), "{name:?}: {got:?}");
                let read: Vec<f64> = decisions
                    .iter()
                    .filter(|d| d.predicate == name.erased() && d.sign != Some(Sign::Negative))
                    .filter_map(|d| d.value)
                    .collect();
                let (least, most) = read
                    .iter()
                    .fold((f64::MAX, f64::MIN), |(l, m), &x| (l.min(x), m.max(x)));
                assert!(least < most, "{name:?}: the two spans read apart: {read:?}");
                assert_eq!(read.last(), Some(&most), "{name:?}, {lean:?}: {read:?}");
            }
        }
    }

    /// **Every decision a cover takes is one expression of its
    /// parameters**: read at one value of the parameter, each decision's
    /// expression valued at another is the margin the reading there
    /// decides, bit for bit. On a crossing and a touch around a whole rim,
    /// whose eight pieces tie but for rounding, and on a touch whose sine
    /// is exactly zero at the first value alone. Red where the record
    /// picks a piece by its margin's value, or a zero read there is taken
    /// for a constant.
    #[test]
    fn a_covers_decisions_hold_at_other_parameters() {
        use geom_core::sym::revalue::{self, Decision};
        type S = geom_core::Sym<f64>;
        /// One contact at the parameter's value, and what it reads.
        type Case = (&'static str, fn(S) -> bool);
        const TURN: (f64, f64) = (0.0, core::f64::consts::TAU);
        fn rim(z: S, r: S) -> Curve3<S> {
            let at = Point3::new(c(0.0), c(0.0), z);
            Curve3::circle(
                at,
                v([0.0, 0.0, 1.0]),
                geom_core::Size::fixture(r),
                v([1.0, 0.0, 0.0]),
            )
        }
        let cases: [Case; 3] = [
            ("a cylinder's rim on a plane", |r| {
                let cylinder = Surface::Cylinder {
                    frame: frame([0.0; 3], [0.0, 0.0, 1.0]),
                    radius: geom::Radius::fixture(r, Tol::witness()),
                };
                let floor = plane([0.0; 3], [0.0, 0.0, 1.0]);
                crossing(&read([&floor, &cylinder], &rim(c(0.0), r), TURN))
            }),
            ("a torus's top on a plane", |r| {
                let minor = r * c(0.25);
                let torus = Surface::Torus {
                    frame: frame([0.0; 3], [0.0, 0.0, 1.0]),
                    ring: geom::RingTorus::fixture(r, minor, Tol::witness()),
                };
                let top = Surface::Plane {
                    frame: geom::Frame::new(
                        Point3::new(c(0.0), c(0.0), minor),
                        v([0.0, 0.0, 1.0]),
                        v([1.0, 0.0, 0.0]),
                    ),
                };
                touching(&read([&top, &torus], &rim(minor, r), TURN))
            }),
            ("a cylinder's tangent plane, turned", |r| {
                let (sin, cos) = (r - c(1.0)).sin_cos();
                let normal = Vec3::new(cos, sin, c(0.0));
                let at = Point3::new(cos * c(3.0), sin * c(3.0), c(0.0));
                let tangent = Surface::Plane {
                    frame: geom::Frame::new(at, normal, v([0.0, 0.0, 1.0])),
                };
                let ruling = Curve3::line(at, geom_core::UnitVec3::along(v([0.0, 0.0, 1.0])));
                let cylinder = cylinder([0.0; 3], [0.0, 0.0, 1.0], 3.0);
                touching(&read([&tangent, &cylinder], &ruling, (0.0, 1.0)))
            }),
        ];
        let symbol = geom_core::ParamSymbol::new(1);
        let budget = geom_core::SymBudget {
            max_terms: 4096,
            max_degree: 128,
        };
        // Each decision `case` takes at the parameter's value `x`, with its
        // expression's value at `at`.
        let built = |(name, case): &Case, x: f64, at: f64| {
            let run = || {
                let (read, decisions) = revalue::record(|| case(S::param(symbol, x)));
                assert!(read, "{name} at {x}");
                let env = |s| (s == symbol).then_some(at);
                let valued = |d: &Decision| {
                    let value = revalue::revalue(d.node, &env);
                    (d.predicate, value.expect("no opaque value"))
                };
                decisions.iter().map(valued).collect::<Vec<_>>()
            };
            geom_core::sym::with_session(budget, run).0
        };
        // A move at which each case's record parted while it was picked by
        // value, or its zero read as a constant.
        let moved = 1.07;
        let parted: Vec<&str> = (cases.iter())
            .filter(|case| built(case, 1.0, moved) != built(case, moved, moved))
            .map(|(name, _)| *name)
            .collect();
        assert!(parted.is_empty(), "decided over another margin: {parted:?}");
    }

    /// **A touch its ruling's factor decides is on the log**: a plane
    /// through a narrow cone's axis, along a ruling that stays within the
    /// band of the axis, where the faces are square and the cone's arm is
    /// what is small, so no reading of the sine alone is a touch. Red where a
    /// touch not recorded as one decision of the sine is not recorded.
    #[test]
    fn a_touch_by_its_rulings_arm_is_on_the_log() {
        // Clear of the apex plane, at most 0.04 of the band's zero off the
        // axis.
        let half = 0.01 * band().zero() / band().escalate();
        let (near, far) = (2.0 * band().escalate(), 4.0 * band().escalate());
        let bracket = geom_core::k_stats::Bracket::open();
        let got = read(
            [&cone([0.0; 3], half), &plane([0.0; 3], [0.0, 1.0, 0.0])],
            &line::<f64>([0.0; 3], [half.sin(), 0.0, half.cos()]),
            (near, far),
        );
        let log = bracket.finish();
        assert!(touching(&got), "{got:?}");
        let touches: Vec<Sign> = (log.verdicts.iter())
            .filter(|v| v.predicate == ContactRead::Touch.erased())
            .map(|v| v.sign)
            .collect();
        assert_eq!(touches, [Sign::Zero], "{:?}", log.verdicts);
    }

    /// **A Zero that no proof was asked of is not called a size**: a touch
    /// whose reach nothing bounds from above is refused with a margin that
    /// is zero in exact arithmetic and `6e-17` in `f64`. One whose
    /// enclosure leaves out 0 is a size, and is called what plain
    /// `Interval` calls it. Red where either is told as the other.
    #[test]
    fn a_refused_touch_nobody_proved_may_be_exact() {
        over_one(0.0, |r| {
            let arm = geom_core::test_support::fixture_lever(c(1.0));
            let zero = r * c(0.1) + r * c(0.2) - r * c(0.3);
            let size = r * c(0.6 * band().zero());
            let bare = touch::<Interval>(
                c::<Interval>(1.0) * c(0.6 * band().zero()),
                None,
                crate::ReachBounds::below_only(geom_core::test_support::fixture_lever(c(1.0))),
                band(),
            );
            let words = |sine: geom_core::Sym<Interval>| {
                touch(sine, None, crate::ReachBounds::below_only(arm), band())
                    .unwrap_err()
                    .to_string()
            };
            let exact = words(zero.abs());
            assert!(
                exact.contains("a zero within the tolerance, which may be exact"),
                "{exact}"
            );
            let sized = bare.unwrap_err().to_string();
            assert!(sized.contains("a near-coincidence"), "{sized}");
            assert_eq!(words(size), sized);
        });
    }

    // -----------------------------------------------------------------
    // An arc row
    // -----------------------------------------------------------------

    /// The unit circle through one radian as the `v`-start row of a ring of
    /// revolution about `z`, its other row `(radius, height)`.
    fn ring<T: Decide>((r1, z1): (f64, f64)) -> Surface<T> {
        let (reach, w) = (1.0 / 0.5_f64.cos(), 0.5_f64.cos());
        let (mut control, mut weights) = (Vec::new(), Vec::new());
        for (theta, reach, w) in [(0.0_f64, 1.0, 1.0), (0.5, reach, w), (1.0, 1.0, 1.0)] {
            for (r, z) in [(1.0, 0.0), (r1, z1)] {
                let r = r * reach;
                control.push(p([r * theta.cos(), r * theta.sin(), z]));
                weights.push(c(w));
            }
        }
        Surface::Nurbs(std::sync::Arc::new(
            geom::NurbsSurface::new(bezier(3), bezier(2), control, weights).unwrap(),
        ))
    }

    /// **An arc row reads its class whichever face it meets**: a cylinder
    /// wall's rim beside the annulus square to it and beside the floor
    /// crosses, and beside the cylinder that runs on below it touches.
    /// Red where an arc rim's image is no row the reader takes.
    #[test]
    fn an_arc_row_reads_its_crossing_and_its_touch() {
        fn cases<T: Decide + Debug>() {
            let up = ring::<T>((1.0, 1.0));
            let carrier = circle(0.0, 1.0);
            let span = (T::zero(), T::one());
            let arm = geom_core::test_support::fixture_lever(T::one());
            let arms = ContactArms {
                crossing: LazyArm::known(arm),
                touching: crate::ReachBounds::exact(arm),
            };
            let class = |other: &Surface<T>| {
                let image = |s: &Surface<T>| {
                    s.spline_chart().map(|_| {
                        crate::edge_nurbs::pick_arc_rim(&carrier, span, s, band())
                            .unwrap()
                            .expect("the rim is a row of the ring")
                    })
                };
                let (a, b) = (image(&up), image(other));
                assert!(matches!(a, Some(crate::Pcurve::IsoArc { .. })));
                let row = |s, image| held(s, &carrier, image);
                let (a, b) = (a.map(|a| row(&up, a)), b.map(|b| row(other, b)));
                contact_over(
                    [(&up, a.as_ref()), (other, b.as_ref())],
                    &carrier,
                    span,
                    arms,
                    band(),
                )
            };
            let got = class(&floor());
            assert!(
                got.as_ref().is_some_and(crossing),
                "{}: the floor: {got:?}",
                T::NAME
            );
            let got = class(&ring((2.0, 0.0)));
            assert!(
                got.as_ref().is_some_and(crossing),
                "{}: the annulus: {got:?}",
                T::NAME
            );
            let got = class(&ring((1.0, -1.0)));
            assert!(
                got.as_ref().is_some_and(touching),
                "{}: the wall below: {got:?}",
                T::NAME
            );
        }
        cases::<f64>();
        cases::<Interval>();
        cases::<geom_core::Dual64>();
    }

    /// **A touch along part of a knot span is read as along all of it**, in
    /// an enclosure too: a cylinder wall beside the one that runs on below
    /// it, over edges that end inside their one span. Red at the least ε
    /// where a product of the rows is cut to the edge's part, and not its
    /// factors: each degree cut widens the enclosure of a zero sine.
    #[test]
    fn a_touch_along_part_of_an_arc_row_is_read() {
        fn cases<T: Decide + Debug>() {
            let (up, below) = (ring::<T>((1.0, 1.0)), ring::<T>((1.0, -1.0)));
            let carrier = circle(0.0, 1.0);
            let arm = geom_core::test_support::fixture_lever(T::one());
            let arms = ContactArms {
                crossing: LazyArm::known(arm),
                touching: crate::ReachBounds::exact(arm),
            };
            let whole = (T::zero(), T::one());
            let image = |s: &Surface<T>| {
                crate::edge_nurbs::pick_arc_rim(&carrier, whole, s, band())
                    .unwrap()
                    .expect("the rim is a row of the ring")
            };
            let (a, b) = (image(&up), image(&below));
            for ends in [(0.0, 1.0), (0.0, 0.5), (0.25, 1.0), (0.1, 0.9)] {
                let span = (c(ends.0), c(ends.1));
                let held = |s, image: &crate::Pcurve<T>| {
                    crate::PcurveCache::certify(image.clone(), span.0, span.1, &carrier, s, band())
                        .expect("the wall holds the edge")
                };
                let (a, b) = (held(&up, &a), held(&below, &b));
                let got = contact_over(
                    [(&up, Some(&a)), (&below, Some(&b))],
                    &carrier,
                    span,
                    arms,
                    band(),
                );
                assert!(
                    got.as_ref().is_some_and(touching),
                    "{}, over {ends:?}: {got:?}",
                    T::NAME
                );
            }
        }
        cases::<f64>();
        cases::<Interval>();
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

    /// **An edge has a direction on every stretch it moves over, however
    /// short it is**: on a spline edge of a metre, whose middle knot span is
    /// half the band long, two walls at a right angle read their crossing.
    /// Red where the direction is asked of the distance the edge runs over
    /// the span, which half the band never is.
    #[test]
    fn an_edge_has_a_direction_on_a_span_shorter_than_the_band() {
        fn case<T: Decide + Debug>() {
            let knots = [0.0, 0.5, 0.5 + 0.5 * band().zero(), 1.0];
            let pair = [[0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].map(|step| Strip::along(&knots, step));
            let got = read_strips::<T>(&pair, &pair[0].curve(), (0.0, 1.0));
            assert!(crossing(&got), "{}: {got:?}", T::NAME);
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **Whether an edge has a direction on a span is decided by the band**
    /// ([`Regular::about`]), of how far it would go at its greatest rate
    /// there over its whole length: standing still, or no more than the
    /// band, it is decided to have none; past the band it has one; and
    /// between, as where a curve slows toward a cusp, the reading is in band
    /// and is handed back as that. No edge that stands still on a span
    /// reaches this from a certificate, which refuses it at
    /// [`crate::CertCheck::ParamSpan`].
    #[test]
    fn a_direction_is_decided_by_the_band() {
        fn case<T: Decide + Debug>() {
            let one = Bern::constant(T::one());
            for (far, reads) in [
                (0.0, Some(false)),
                (0.5, Some(false)),
                (3.0, None),
                (30.0, Some(true)),
            ] {
                // The span is a quarter of the edge.
                let rate = c::<T>(0.25 * far * band().zero());
                let run = Bern::constant(rate * rate);
                let normal = Bern::constant(rate * rate);
                let read =
                    Regular::about((&run, T::one(), c(4.0)), &[(&normal, &one)], &[], band());
                let got = match read {
                    Regular::Decided => Some(true),
                    Regular::Undecided(cause) => {
                        assert_eq!(cause.predicate, ContactRead::RowRegular.erased());
                        cause.margin.rejected_sign().map(|_| false)
                    }
                    Regular::ByConstruction => unreachable!("it was asked"),
                };
                assert_eq!(got, reads, "{}: {far} of the band: {read:?}", T::NAME);
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **The spans an edge runs over are found by length**: an edge that
    /// ends within the band past a knot stops at the knot, and one that
    /// ends a metre past it reads the span past it, at one difference of
    /// parameters; an end span within the band is left out, and one a
    /// little past it is read, as are two that are past it together; and an
    /// edge that is not past the band in all escalates.
    #[test]
    fn an_edges_spans_are_found_by_length() {
        let e = band().zero();
        let read = |breaks: &[f64], speeds: &[f64], ends| {
            spans_within(breaks, speeds, ends, band()).map(|r| r.map(|(j, _)| j))
        };
        let knots = [0.0, 1.0, 2.0];
        assert_eq!(read(&knots, &[1.0, 1.0], (0.0, 1.0 + 0.5 * e)), Ok([0, 0]));
        assert_eq!(
            read(&knots, &[1.0, 2.0 / e], (0.0, 1.0 + 0.5 * e)),
            Ok([0, 1])
        );
        assert_eq!(read(&knots, &[1.0, 0.5 * e], (0.0, 2.0)), Ok([0, 0]));
        for past in [1.1, 3.0, 9.0, 11.0] {
            assert_eq!(read(&knots, &[1.0, past * e], (0.0, 2.0)), Ok([0, 1]));
            assert_eq!(read(&knots, &[past * e, 1.0], (0.0, 2.0)), Ok([0, 1]));
        }
        assert!(read(&knots, &[3.0 * e, 1.0], (0.0, 1.0)).is_err());
        assert!(read(&knots, &[0.5 * e, 0.25 * e], (0.0, 2.0)).is_err());
        // Two spans each within the band are no sliver together: what is
        // left out is measured to the edge's end, not span by span.
        let four = [0.0, 1.0, 2.0, 3.0];
        assert_eq!(
            read(&four, &[1.0, 0.9 * e, 0.9 * e], (0.0, 3.0)),
            Ok([0, 1])
        );
        assert_eq!(
            read(&four, &[0.9 * e, 0.9 * e, 1.0], (0.0, 3.0)),
            Ok([1, 2])
        );
        // The cut of an edge that ends inside a span is where it ends, and
        // no piece runs past a knot its end is within the band of.
        let at = |ends| spans_within(&knots, &[1.0, 1.0], ends, band()).unwrap();
        assert_eq!(at((0.25, 1.5)), [(0, Some(0.25)), (1, Some(0.5))]);
        assert_eq!(at((1.0 - 0.5 * e, 2.0)), [(1, None), (1, None)]);
        assert_eq!(at((0.0, 1.0 + 0.5 * e)), [(0, None), (0, None)]);
        // One a little past the band of it is read to where the edge ends.
        let [(first, _), (last, to)] = at((0.0, 1.0 + 3.0 * e));
        assert_eq!((first, last), (0, 1));
        let to = to.expect("read to where the edge ends");
        assert!((to - 3.0 * e).abs() < 1e-3 * e, "{to:e}");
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
                wall.held_weights().iter().step_by(2).copied().collect(),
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

    /// **What an edge leaves of a knot span at its end hides nothing longer
    /// than ε.** An edge that ends `k` ε of metres past a knot, at either
    /// end, reads a crease that runs one way as a crossing at every `k`:
    /// where the edge ends beside a knot is no fact about its faces. Red
    /// where a length in the band's gap is refused.
    ///
    /// Where the row's own knot span is `k` ε long and the crease turns in
    /// it, no one class is read once it is past ε. Under ε it is left out,
    /// and the turn it hides is within ε of the edge's end, where the
    /// vertex stands. Red where a stretch past ε is left out.
    #[test]
    fn an_end_span_a_few_eps_long_is_read_as_it_runs() {
        fn case<T: Decide + Debug>() {
            let flat = off(1.0, [0.0; 3]);
            for k in [0.5, 1.5, 3.0, 9.0, 30.0] {
                let sliver = k * band().zero();
                for ends in [(0.0, 1.0 + sliver), (1.0 - sliver, 1.75)] {
                    let row = Row::of(&[0.0, 1.0, 2.0], &[0.0, 1.0, 2.0], ends);
                    let steady = row.read::<T>([&flat, &off(-1.0, [0.5; 3])]).expect("held");
                    assert!(crossing(&steady), "{k} ε past the knot: {steady:?}");
                }
                for (x, turn) in [
                    ([0.0, 1.0, 1.0 + sliver], [0.5, 0.5, -0.5]),
                    ([0.0, sliver, 1.0 + sliver], [-0.5, 0.5, 0.5]),
                ] {
                    let row = Row::of(&x, &x, (x[0], x[2]));
                    let turns = row.read::<T>([&flat, &off(-1.0, turn)]).expect("held");
                    assert_eq!(
                        matches!(turns, Ok(Contact::Crossing(_) | Contact::Touching)),
                        k < 1.0,
                        "a turn in the last {k} ε: {turns:?}"
                    );
                }
            }
        }
        case::<f64>();
        case::<Interval>();
    }

    /// **A spline carrier's tangent on an end piece a few ε long is the
    /// carrier's**: the piece is cut from its knot span's derivative row, whose
    /// digits do not go with its length. Red where the point's row is cut
    /// first: its derivative is then the difference of points a few ε apart,
    /// a metre and more from the origin.
    #[test]
    fn a_carriers_tangent_on_a_few_eps_long_end_piece_keeps_its_digits() {
        let curve = geom::NurbsCurve3::new(
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 2.0, 2.0, 2.0], 2)
                .unwrap(),
            [
                [3.0, 1.0, 7.0],
                [3.5, 1.2, 7.1],
                [4.1, 0.7, 7.9],
                [4.3, 1.9, 8.3],
            ]
            .map(|[x, y, z]| Point3::new(x, y, z))
            .to_vec(),
            vec![1.0; 4],
        )
        .unwrap();
        for k in [3.0, 30.0] {
            let end = 1.0 + k * band().zero();
            let pieces = nurbs_pieces(&curve, (0.0, end), band()).unwrap().unwrap();
            assert_eq!(pieces.len(), 2, "{k} ε past the knot");
            let d = pieces[1].0.d.clone().map(|c| c.0[0]);
            let got = Vec3::new(d[0], d[1], d[2]).normalize();
            let off = (got - curve.deriv(1.0).normalize()).norm();
            assert!(
                off < 1e-13,
                "{k} ε past the knot, the tangent is off by {off:e}"
            );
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

    /// **The length read between two places on a row is no less than the
    /// row's own**, span by span, and signed by the way between them. The
    /// row climbs along `x`, so its length is the difference of its ends'.
    /// Red where the row's weights are left out of its speed.
    #[test]
    fn a_rows_stretch_is_no_shorter_than_the_row() {
        let mut rng = test_utils::fuzz::start("contact_row_stretch");
        for _ in 0..test_utils::fuzz::scaled(500) {
            let row = drawn(&mut rng);
            let wall = row.wall::<f64>(&vec![[0.0, 1.0, 0.0]; row.x.len()]);
            let posed = Posed {
                chart: wall.clone(),
                flips: false,
            };
            let spans = RowSpans::of(&posed.row_curve().unwrap()).unwrap();
            let runs = runs_over(&row.knots, &spans.speeds, row.ends);
            assert_eq!(runs.len(), row.knots.len() - 1);
            let way = (row.ends.1 - row.ends.0).signum();
            for (k, run) in row.knots.windows(2).zip(runs) {
                let x = |u: f64| wall.eval(u.clamp(k[0], k[1]), 0.0).x;
                let own = x(row.ends.1) - x(row.ends.0);
                assert!(
                    run * way >= own * way * (1.0 - 1e-6) - 1e-14,
                    "{row:?} over {k:?}: read {run:e}, runs {own:e} ({})",
                    test_utils::fuzz::replay()
                );
            }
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
            matches!(&got, Err(cause) if cause.predicate == ContactRead::RowOrder.erased()),
            "{got:?}"
        );
    }

    /// **One twisted surface cut into two walls along the edge touches
    /// itself, wherever each wall's knots lie**: each wall has a knot in
    /// the middle of a climb that its shape does not turn at, half a band
    /// from the other's, five or a hundred. The climb is 45° over the edge,
    /// or over sixty bands of it. Red where the stretch before a cut reads
    /// each wall up to its own breakpoint, so one wall behind the other: up
    /// the steep climb half a band behind is a lean past the band already.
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
                    assert_eq!(
                        got,
                        Some(false),
                        "a climb over {over}, knots {apart} bands apart, at {scalar}"
                    );
                }
            }
        }
    }

    /// **Knots a surface does not turn at change no class where they lie
    /// together**: one surface that climbs 45° over a millimetre, or over
    /// sixty bands, cut into two walls that each have two such knots close
    /// together, the one's pair at the other's or beside it by up to half a
    /// band. The walls touch, and leaning they cross. Red where such a run is
    /// read with the walls' spans laid on each other alone: they lean by what
    /// the surface climbs over the offset, which reads as a turn.
    #[test]
    fn a_run_of_knots_beside_the_other_walls_changes_no_class() {
        let e = band().zero();
        for over in [1e6 * e, 60.0 * e] {
            let wall = |knots: [f64; 2], y: f64, lean: f64| {
                let mut knots = vec![-0.5, -over / 2.0, knots[0], knots[1], over / 2.0, 0.5];
                knots.dedup();
                let mut wall = Strip::along(&knots, [0.0, y, 0.0]);
                for (step, &x) in wall.steps.iter_mut().zip(&knots) {
                    step[2] = y * (x / over + 0.5).clamp(0.0, 1.0) + lean;
                }
                wall
            };
            for (offset, short) in [(0.0, 0.1), (0.5, 0.1), (-0.5, 0.1), (0.3, 0.3)] {
                for (lean, crosses) in [(0.0, false), (0.002, true), (0.05, true)] {
                    let pair = [
                        wall([0.0, short * e], 1.0, 0.0),
                        wall([offset * e, (offset + short) * e], -1.0, lean),
                    ];
                    let what = format!("{over:e} long, {offset} bands beside, leaning {lean}");
                    let edge = line([0.0; 3], [1.0, 0.0, 0.0]);
                    let got = read_strips::<f64>(&pair, &edge, (-0.5, 0.5));
                    let right = match &got {
                        Ok(Contact::Touching) => !crosses,
                        Ok(Contact::Crossing(k)) => crosses && k.sign == NonzeroSign::Positive,
                        _ => false,
                    };
                    assert!(right, "{what}: {got:?}");
                    // Over a box joints at one place are not known to be, and
                    // the class is the same.
                    if offset == 0.0 && lean == 0.0 && over < 1e6 * e {
                        for (scalar, boxed) in at_every_scalar(&pair) {
                            assert_eq!(boxed, Some(false), "{what}, at {scalar}");
                        }
                    }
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
            let cover = net_pieces(
                &along,
                &plus,
                Partner::Row(&minus),
                ends,
                Asked::Contact,
                band(),
            );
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

    /// **Every span inside the edge is read, and one that the edge holds no
    /// more than the band of at an end is not**: walls on `[0, 1, 2]`, or
    /// with a span shorter than the band at the edge's end or in its middle, read along edges ending beside a knot, each
    /// stretch by its ends. A wall can climb over the shortest span. Red
    /// where a short span is passed over, or a rounding of the next one read.
    #[test]
    fn a_span_inside_the_edge_is_never_passed_over() {
        let e = band().zero();
        let ends = |rows: [&[f64]; 2], (t0, t1): (f64, f64)| -> Vec<(f64, f64)> {
            let line = line([0.0; 3], [1.0, 0.0, 0.0]);
            let edge = EdgeSpans::of(&line, (t0, t1)).unwrap();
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
        // A span of half the band at the edge's end is the vertex's, on one
        // wall or on both, and whole inside the edge it is read.
        let short_last: &[f64] = &[0.0, 1.0, 1.0 + 0.5 * e];
        let to = (0.0, 1.0 + 0.5 * e);
        assert_eq!(ends([short_last; 2], to), [(0.0, 1.0)]);
        assert_eq!(ends([short_last, &[0.0, to.1]], to), [(0.0, 1.0)]);
        let short_first: &[f64] = &[0.0, 0.5 * e, 1.0];
        assert_eq!(ends([short_first; 2], (0.0, 1.0)), [(0.5 * e, 1.0)]);
        let short_middle: &[f64] = &[0.0, 1.0, 1.0 + 0.5 * e, 2.0];
        assert_eq!(ends([short_middle; 2], (0.0, 2.0)).len(), 3);
        // Two walls' breakpoints within the band are one cut, and apart two.
        assert_eq!(
            ends([three, &[0.0, 1.0 + 0.5 * e, 2.0]], (0.0, 2.0)).len(),
            2
        );
        assert_eq!(ends([three, &[0.0, 1.5, 2.0]], (0.0, 2.0)).len(), 3);
    }
}
