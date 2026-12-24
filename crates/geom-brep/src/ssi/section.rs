//! **Plane × one boundary curve** ([`boundary_section`]): where a NURBS
//! curve meets a plane, decided once, as a one-dimensional problem.
//!
//! The plane distance along the curve is `φ(t) = n·(C(t) − p₀)`. On a
//! rational curve `φ = h / W` with `h = Σ Nᵢ·wᵢ·dᵢ`, `W = Σ Nᵢ·wᵢ` and
//! `dᵢ = n·(Pᵢ − p₀)`, and the weights are positive, so `φ` and the
//! polynomial `h` share their zeros and their sign. The section reads
//! both from Bernstein coefficients in interval arithmetic: a cell of
//! the curve's parameter is clear when `h`'s coefficients over it are
//! one-signed, and the cells left at the floor hold every root.
//!
//! Two readings come out:
//!
//! - **`On`**: the curve lies within the band of the plane. The margin
//!   is the curve's certified sup distance from the plane, `max |dᵢ|`
//!   (the rational hull: `φ` is a convex combination of the `dᵢ`), and
//!   it is `On` where that margin is not decided positive. Its sign along
//!   the curve is read on a refined hull ([`refined_sign`]): a piece
//!   whose `h` coefficients straddle zero is halved until they are
//!   one-signed; opposite signs, or a halving that does not narrow a
//!   piece's hull, read no sign, and a side whose halvings pass
//!   [`SIDE_SIGN_HALVINGS`] refuses ([`SsiError::SideSignBudget`]).
//! - **Roots**: otherwise, each root isolated to the floor, the curve's
//!   accounting floor in metres minted over its parameter domain at its
//!   speed. A root away from the curve's ends is decided transversal
//!   along the curve: the slope `|dφ/ds|`, a sine levered by the
//!   caller's arm, must clear the band, or the plane grazes the curve
//!   there ([`SsiError::BoundaryGraze`]). A root within the floor of an
//!   end is reported as such and left to the caller, which knows what
//!   that end is (a corner of a wall, a vertex of a face).
//!
//! The SSI's boundary pass calls this on the four sides of a wall's
//! knot rectangle (`super::boundary`). Limb 3's side arm reads any
//! stretch of a side through [`SectionReader`]: the same pieces cut to
//! the stretch ([`Stretch`]), its distance and its refined sign read as
//! the whole side's are.

use crate::ssi::boundary::BoundaryRead;
use geom::NurbsCurve3;
use geom_core::Bounds;
use geom_core::bisect::{Budget, Exhausted, Step, bisect_within};
use geom_core::interval::certification::Certification;
use geom_core::interval::max_bound;
use geom_core::k_stats::decide;
use geom_core::spline::compose::{ComposedCurve, StretchForm};
use geom_core::spline::weight_scale::unit_scale_exact;
use geom_core::spline::{RingRefinement, restrict_segment};
use geom_core::{Band, Decide, Ends, Indeterminate, Interval, Margin, Sign, SupSpeed, Vec3};

use super::SsiError;
use super::exhaust::{ParamSpan, SweepFloor, isolate_section};
use super::residual::ImplicitForm;
use crate::dihedral::decide_reported;
use crate::recourse::{Refused, RefusedArm};

/// What a plane is to one boundary curve ([`boundary_section`]).
#[derive(Clone, Debug)]
pub enum BoundarySection {
    /// The curve lies within the band of the plane along its whole
    /// length: its certified sup distance from the plane, `sup`, in
    /// metres, is not decided positive.
    On {
        /// The certified sup of `|φ|` over the curve, in metres.
        sup: f64,
        /// Whether `sup` is decided Zero (D4: within ε it is zero, so
        /// its sign decides nothing); else it is in band.
        zero: bool,
        /// The sign of `φ` along the whole curve, where its hull, refined
        /// where it straddles zero, is certified one-signed: `Some(true)`
        /// for the plane's positive side.
        side_of_plane: Option<bool>,
    },
    /// The curve meets the plane at isolated roots, or not at all.
    Roots {
        /// The roots away from the curve's ends, each decided
        /// transversal, in ascending parameter order.
        interior: Vec<SectionRoot>,
        /// A root within the floor of the curve's first end, if any.
        at_start: Option<SectionRoot>,
        /// A root within the floor of the curve's last end, if any.
        at_end: Option<SectionRoot>,
    },
}

impl BoundarySection {
    /// Whether the curve was searched and has no root.
    pub(crate) fn is_rootless(&self) -> bool {
        matches!(
            self,
            Self::Roots {
                interior,
                at_start: None,
                at_end: None,
            } if interior.is_empty()
        )
    }
}

/// One isolated root of the plane distance along a boundary curve.
#[derive(Clone, Copy, Debug)]
pub struct SectionRoot {
    /// The parameter interval the root lies in, no wider than the floor
    /// (a run of floor cells, for a root on a cell's end).
    pub bracket: (f64, f64),
    /// A certified lower bound on `|dφ/ds|` over the bracket where `φ`
    /// vanishes: the sine of the angle between the curve and the plane.
    /// `0` where the bound straddles, `NaN` where it is refused.
    pub slope: f64,
    /// The sign of `dφ/dt` over the bracket, where it is one-signed.
    pub rising: Option<bool>,
}

/// How a band-decided refusal was read: definitely in the zero band, or
/// in the band's escalation zone.
#[derive(Clone, Debug)]
pub enum BandVerdict {
    /// The margin decided zero, where zero does not pass.
    Refused(Refused),
    /// The margin landed in the band, or was poisoned.
    Undecided(Indeterminate),
}

impl BandVerdict {
    /// The refused arm this verdict is, for the decision's ending.
    #[must_use]
    pub fn arm(&self) -> RefusedArm<'_> {
        match self {
            Self::Refused(r) => r.arm(),
            Self::Undecided(cause) => RefusedArm::Undecided(cause),
        }
    }

    /// The verdict's margin as text.
    #[must_use]
    pub fn margin_text(&self) -> String {
        match self {
            Self::Refused(r) => format!("{:e}", r.margin()),
            Self::Undecided(cause) => cause.payload().to_string(),
        }
    }
}

/// The verdict of the decision `predicate` on `margin` where it does
/// not pass: refused in the band or definitely, or undecided. `None`
/// where it passes positive.
pub(crate) fn band_verdict<N: geom_core::decision::Names, T: Decide>(
    predicate: N,
    margin: Margin<T>,
    band: Band,
) -> Option<BandVerdict> {
    match decide_reported(predicate, margin, band) {
        Ok(decided) => Refused::of(decided, band).map(BandVerdict::Refused),
        Err(cause) => Some(BandVerdict::Undecided(N::erase(cause))),
    }
}

/// One Bézier piece: its parameter interval, and the Bernstein
/// coefficients of `h` and of `W` over it.
type Piece = ((f64, f64), Vec<Interval>, Vec<Interval>);

/// The Bernstein coefficients of `h` and `W` over each Bézier piece of
/// a curve, with each piece's parameter interval.
struct Pieces {
    /// The pieces, ascending.
    pieces: Vec<Piece>,
    /// How `φ` reads in metres, for a partner read by its form; `None`
    /// for a plane read by its origin and normal ([`boundary_section`]),
    /// whose `φ` is its distance.
    scale: Option<Scale>,
    /// The stored partner's `φ` less the one read: a lifted form's lift
    /// ([`ImplicitForm::lifted`]), and zero for a plane read by its own
    /// origin and normal, which is the stored one.
    lift: Interval,
}

/// **A partner's `φ` in metres along a curve, read by its form**: `φ` is the
/// partner's canonical form `f` ([`ImplicitForm`]), read against the band
/// at the foot ([`ImplicitForm::foot_metres`]), and, looser, through its
/// divisor over the control hull in the partner's frame of the stretch
/// read, which holds every point of it.
struct Scale {
    form: ImplicitForm,
    /// The whole curve's control hull.
    hull: Vec3<Interval>,
    /// Each piece's points in the partner's frame, as the rows of their
    /// three weighted coordinates and of the weight.
    points: Vec<[Vec<Interval>; 4]>,
}

impl Scale {
    /// The form's distance over the rows `h`, `W` and gauge of a stretch
    /// of one piece ([`ImplicitForm::foot_metres`]). `φ` over the gauge,
    /// and the gauge, are quotients of rows on one basis, so each lies in
    /// the hull of its coefficients' quotients where the denominators are
    /// of one sign: `φ` is divided coefficient by coefficient by what
    /// divides it there, as [`ratio_hull`] divides it by the weights. No
    /// bound where the gauge is not of one sign over the stretch (a curve
    /// level with the cone's apex somewhere).
    fn foot(
        &self,
        (h, w): (&[Interval], &[Interval]),
        gauge: Option<&[Interval]>,
    ) -> (f64, Option<f64>) {
        let g = match gauge {
            Some(g) => g,
            // A form that has a gauge is not read without it.
            None if self.form.is_gauged() => return (0.0, None),
            None => w,
        };
        let Some(positive) = sign(hull(g)) else {
            return (0.0, None);
        };
        let quotient = |n: &[Interval], d: &[Interval]| {
            hull(&n.iter().zip(d).map(|(n, d)| *n / *d).collect::<Vec<_>>())
        };
        let ratio = quotient(h, g);
        let ratio = if positive { ratio } else { -ratio };
        self.form.foot_metres(ratio, size(quotient(g, w)))
    }
}

/// The control hull of a stretch of one piece, from its points' rows
/// ([`Scale::points`]) cut to it.
fn points_hull(rows: &[Vec<Interval>; 4]) -> Vec3<Interval> {
    let [x, y, z, w] = rows;
    let coordinate =
        |c: &[Interval]| hull(&c.iter().zip(w).map(|(c, w)| *c / *w).collect::<Vec<_>>());
    Vec3::new(coordinate(x), coordinate(y), coordinate(z))
}

/// `[lo, hi]` cut to `[a, b]`, where they overlap.
fn overlap((k0, k1): (f64, f64), (a, b): (f64, f64)) -> Option<(f64, f64)> {
    let (lo, hi) = (a.max(k0), b.min(k1));
    (lo < hi || (lo == hi && a == b)).then_some((lo, hi))
}

/// How many stretches a piece of a curve is worth to
/// [`Pieces::distance_metres`] (D9, a fixed rule): nine halvings of every
/// stretch, or as deep as the parameter goes where few of them read past
/// the band, as beside a cone's apex, where a stretch reads its distance
/// only once it is no longer than that.
const DISTANCE_READS: usize = 1024;

/// The relative width at which [`Pieces::distance_metres`] stops: what is
/// left between the bounds is their rounding, which no halving narrows.
const DISTANCE_ROUNDING: f64 = 1e-9;

impl Pieces {
    /// The curve's pieces: every interior knot raised to multiplicity
    /// `p` (exact in ℝ, applied in interval arithmetic), so the control
    /// net is the pieces' Bernstein coefficients end to end.
    fn of(curve: &NurbsCurve3<f64>, plane: &geom::Frame<f64>) -> Option<Self> {
        let (origin, [_, _, normal]) = super::residual::certified_frame(plane);
        let (n, o) = (normal.to_array(), origin.to_array());
        let control: Vec<[Interval; 3]> = curve
            .control()
            .iter()
            .map(|c| [c.x, c.y, c.z].map(Interval::point))
            .collect();
        Self::enclosed(curve.knots_f64_interim(), &control, curve.weights(), (o, n))
    }

    /// **The curve's pieces against a partner's form**: `φ = f∘C`, the
    /// partner's canonical form along the curve, in rational Bernstein
    /// form over the curve's knot spans
    /// ([`ComposedCurve`], the curve ×
    /// face table's ring composite), the curve's net written in the
    /// partner's frame in certification arithmetic. Its denominator is a
    /// power of the weight function, of the numerator's degree, and its
    /// coefficients are positive, so `φ = h/W` as on the plane.
    fn implicit(curve: &NurbsCurve3<f64>, form: &ImplicitForm) -> Option<Self> {
        let control: Vec<[Interval; 3]> = curve
            .control()
            .iter()
            .map(|c| [c.x, c.y, c.z].map(Interval::point))
            .collect();
        Self::implicit_enclosed(curve.knots_f64_interim(), &control, curve.weights(), form)
    }

    /// [`Pieces::implicit`] from a curve's parts, its control points
    /// enclosed: the one arithmetic the boundary pass and limb 3's side
    /// arm read a side against the partner by ([`SectionReader`]).
    fn implicit_enclosed(
        kv: &geom_core::spline::KnotVector,
        control: &[[Interval; 3]],
        weights: &[f64],
        form: &ImplicitForm,
    ) -> Option<Self> {
        let framed: Vec<Vec3<Interval>> = control
            .iter()
            .map(|&[x, y, z]| form.framed(super::enclose::Box3 { x, y, z }))
            .collect();
        if !framed
            .iter()
            .all(|g| g.x.is_certified() && g.y.is_certified() && g.z.is_certified())
        {
            return None;
        }
        let coords = [
            framed.iter().map(|g| g.x).collect::<Vec<_>>(),
            framed.iter().map(|g| g.y).collect(),
            framed.iter().map(|g| g.z).collect(),
        ];
        // The weights at unit scale where that is exact, as on the plane:
        // numerator and denominator carry one power of the factor.
        let weights: Vec<f64> =
            unit_scale_exact(weights).map_or_else(|| weights.to_vec(), |(_, scaled)| scaled);
        let surface = form.form().canonical();
        let composed = ComposedCurve::new(kv, &weights, &coords, &surface).ok()?;
        let composite = composed.spans().form();
        let pieces: Vec<Piece> = composite
            .num
            .breaks()
            .windows(2)
            .zip(composite.num.spans().iter().zip(composite.den.spans()))
            .map(|(k, (h, w))| ((k[0], k[1]), h.clone(), w.clone()))
            .collect();
        if pieces.is_empty() || pieces.iter().any(|(_, h, w)| h.len() != w.len()) {
            return None;
        }
        let hull = Vec3::new(hull(&coords[0]), hull(&coords[1]), hull(&coords[2]));
        let points = (0..pieces.len())
            .map(|j| composed.spans().rows(j))
            .collect();
        Some(Self {
            pieces,
            scale: Some(Scale {
                form: form.clone(),
                hull,
                points,
            }),
            lift: form.lift(),
        })
    }

    /// **Each piece of the stretch `[a, b]` bounded below and above in
    /// metres from the partner**, both ends holding at every point of it:
    /// the better of the reading at the foot ([`Scale::foot`]) and the one
    /// through the divisor over the stretch's own control hull
    /// ([`ImplicitForm::floor_metres`], [`ImplicitForm::ceiling_metres`]),
    /// which reads a stretch the foot does not, one through the level of a
    /// cone's apex.
    fn metres_by_piece(&self, a: f64, b: f64) -> Vec<(f64, f64)> {
        let near = super::enclose::zero_free_lower_bound;
        let Some(scale) = &self.scale else {
            let phi = self
                .over(a, b)
                .iter()
                .map(|(h, w)| ratio_hull(core::iter::once((h, w))))
                .collect::<Vec<_>>();
            return phi.into_iter().map(|p| (near(p), magnitude(p))).collect();
        };
        let surface = scale.form.form().canonical();
        let read = |((k, _, _), rows): (&Piece, &[Vec<Interval>; 4])| {
            let to = overlap(*k, (a, b))?;
            let rows = rows.each_ref().map(|row| restrict_segment(row, *k, to));
            let along = StretchForm::of(&rows, &surface);
            let phi = size(ratio_hull(core::iter::once((&along.num, &along.den))));
            let hull = points_hull(&rows);
            let (lower, upper) = scale.foot((&along.num, &along.den), along.gauge.as_deref());
            let ceiling = scale.form.ceiling_metres(magnitude(phi), hull);
            Some((
                near(scale.form.floor_metres(phi, hull)).max(lower),
                upper.map_or(ceiling, |foot| foot.min(ceiling)),
            ))
        };
        self.pieces
            .iter()
            .zip(&scale.points)
            .filter_map(read)
            .collect()
    }

    /// An upper bound in metres on the distance of the stretch `[a, b]`
    /// from the partner ([`Self::metres_by_piece`]).
    fn metres_over(&self, a: f64, b: f64) -> f64 {
        let pieces = self.metres_by_piece(a, b).into_iter();
        pieces
            .map(|(_, upper)| upper)
            .reduce(max_bound)
            .unwrap_or(f64::INFINITY)
    }

    /// A lower bound in metres on the distance of the curve's point at `t`
    /// from the partner ([`Self::metres_by_piece`]): at a break two pieces
    /// hold the point, and either bounds it.
    fn metres_at(&self, t: f64) -> f64 {
        let pieces = self.metres_by_piece(t, t).into_iter();
        pieces.map(|(lower, _)| lower).fold(0.0, f64::max)
    }

    /// **The curve's greatest distance from the partner in metres,
    /// enclosed as far as `band` needs**: its stretches, a piece each to
    /// begin with, bounded above ([`Self::metres_over`]), and their ends
    /// bounded below ([`Self::metres_at`]). An upper bound alone never shows
    /// a curve past the band; a point of it does. The stretches that read
    /// past the band's outer edge are halved, [`DISTANCE_READS`] read for
    /// each piece at most, until the enclosure lies on one side of that edge
    /// or has only rounding left in it, a curve level with the edge. The inner edge is
    /// not cut for: a side not shown within ε is reported as near, which is
    /// no silence.
    fn distance_metres(&self, band: Band) -> Interval {
        let past = band.escalate();
        let mut stretches: Vec<_> = self.pieces.iter().map(|&(k, _, _)| k).collect();
        let mut lower = stretches.iter().fold(0.0_f64, |m, &(a, b)| {
            m.max(self.metres_at(a)).max(self.metres_at(b))
        });
        // The greatest bound of the stretches that lie short of the edge.
        let mut settled = 0.0_f64;
        let mut left = DISTANCE_READS.saturating_mul(self.pieces.len());
        let upper = loop {
            left = left.saturating_sub(stretches.len());
            let mut far = Vec::new();
            let mut upper = settled;
            for (a, b) in stretches {
                let bound = self.metres_over(a, b);
                upper = max_bound(upper, bound);
                if bound < past {
                    settled = settled.max(bound);
                } else {
                    far.push((a, b));
                }
            }
            let rounding = upper - lower <= upper * DISTANCE_ROUNDING;
            let whole = far.iter().any(|&(a, b)| {
                let m = geom::mid_param(a, b);
                m <= a || m >= b
            });
            if far.is_empty() || lower >= past || rounding || whole || 2 * far.len() > left {
                break upper;
            }
            stretches = Vec::with_capacity(2 * far.len());
            for (a, b) in far {
                let m = geom::mid_param(a, b);
                lower = lower.max(self.metres_at(m));
                stretches.extend([(a, m), (m, b)]);
            }
        };
        Interval::from_bounds(lower.min(upper), upper)
    }

    /// An upper bound on `‖∇f‖` over the curve, which a slope of a
    /// form's `φ` is divided by to read as a sine; `None` on a plane read
    /// by its origin and normal, whose normal is a unit.
    fn gradient_sup(&self) -> Option<f64> {
        self.scale.as_ref().map(|s| s.form.gradient_sup(s.hull))
    }

    /// [`Pieces::of`] from a curve's parts, its control points enclosed:
    /// the one arithmetic both the boundary pass and limb 3's side arm
    /// read ([`SectionReader`]).
    fn enclosed(
        kv: &geom_core::spline::KnotVector,
        control: &[[Interval; 3]],
        weights: &[f64],
        (o, n): ([Interval; 3], [Interval; 3]),
    ) -> Option<Self> {
        let p = kv.degree();
        // The weights at unit scale where that is exact, which moves
        // neither the curve, `φ = h/W` nor `h`'s sign, so a net of tiny
        // weights does not underflow `h`.
        let weights: Vec<f64> =
            unit_scale_exact(weights).map_or_else(|| weights.to_vec(), |(_, scaled)| scaled);
        let h: Vec<Interval> = control
            .iter()
            .zip(&weights)
            .map(|(c, &w)| {
                let d = c
                    .iter()
                    .zip(n.iter().zip(o.iter()))
                    .fold(Interval::point(0.0), |acc, (x, (nk, ok))| {
                        acc + *nk * (*x - *ok)
                    });
                Interval::point(w) * d
            })
            .collect();
        // `W` from the same scaled weights as `h`: `φ = h/W` only when
        // both carry the one factor.
        let w: Vec<Interval> = weights.iter().map(|&w| Interval::point(w)).collect();
        let add: Vec<f64> = kv
            .interior_knots()
            .flat_map(|(k, mult)| core::iter::repeat_n(k, p.saturating_sub(mult)))
            .collect();
        let refinement = RingRefinement::new(kv, &add).ok()?;
        let (h, w) = (refinement.refine(&h), refinement.refine(&w));
        let knots = refinement.knots();
        let breaks: Vec<f64> = knots.breakpoints().collect();
        let mut pieces = Vec::new();
        for (i, pair) in breaks.windows(2).enumerate() {
            let lo = i * p;
            let (Some(hc), Some(wc)) = (h.get(lo..=lo + p), w.get(lo..=lo + p)) else {
                return None;
            };
            pieces.push(((pair[0], pair[1]), hc.to_vec(), wc.to_vec()));
        }
        Some(Self {
            pieces,
            scale: None,
            lift: Interval::point(0.0),
        })
    }

    /// The plane distance `φ = h/W` over the whole curve, enclosed
    /// ([`ratio_hull`]).
    fn distance(&self) -> Interval {
        ratio_hull(self.pieces.iter().map(|(_, hc, wc)| (hc, wc)))
    }

    /// The sign of the stored partner's `φ` along the whole curve
    /// ([`stored_sign`]).
    fn sign(&self, budget: &mut usize) -> Result<Option<bool>, SignBudget> {
        stored_sign(
            self.pieces.iter().map(|(_, hc, wc)| (hc, wc)),
            self.lift,
            budget,
        )
    }

    /// Each piece overlapping `[a, b]`, with the overlap.
    fn cuts(&self, a: f64, b: f64) -> Vec<(&Piece, (f64, f64))> {
        let mut out = Vec::new();
        for piece in &self.pieces {
            if let Some(cut) = overlap(piece.0, (a, b)) {
                out.push((piece, cut));
            }
        }
        out
    }

    /// For each piece overlapping `[a, b]`: the Bernstein coefficients
    /// of `h` and `W` over the overlap.
    fn over(&self, a: f64, b: f64) -> Vec<(Vec<Interval>, Vec<Interval>)> {
        self.cuts(a, b)
            .into_iter()
            .map(|((k, hc, wc), cut)| {
                (restrict_segment(hc, *k, cut), restrict_segment(wc, *k, cut))
            })
            .collect()
    }

    /// For each piece overlapping `[a, b]`: the Bernstein coefficients
    /// of `dh/dt` over the overlap.
    fn slope_over(&self, a: f64, b: f64) -> Vec<Vec<Interval>> {
        self.cuts(a, b)
            .into_iter()
            .map(|(((k0, k1), hc, _), cut)| {
                let span = Interval::point(*k1) - Interval::point(*k0);
                #[allow(clippy::cast_precision_loss)]
                let pf = Interval::point((hc.len() - 1) as f64);
                let dh: Vec<Interval> = hc.windows(2).map(|c| pf * (c[1] - c[0]) / span).collect();
                restrict_segment(&dh, (*k0, *k1), cut)
            })
            .collect()
    }
}

/// The hull of the Bernstein ratios `h_i/W_i` of pieces (every weight
/// positive): an enclosure of `φ = h/W` over them.
fn ratio_hull<'a>(
    pieces: impl Iterator<Item = (&'a Vec<Interval>, &'a Vec<Interval>)>,
) -> Interval {
    pieces
        .flat_map(|(hc, wc)| hc.iter().zip(wc).map(|(h, w)| *h / *w))
        .reduce(Interval::hull)
        .unwrap_or_else(Interval::refused)
}

/// How many halvings one read of a side's sign may spend
/// ([`refined_sign`]): a named resource wall (D9), the size of the cell
/// budget.
pub(crate) const SIDE_SIGN_HALVINGS: usize = 200_000;

/// A side's sign was not resolved within its halvings
/// ([`SIDE_SIGN_HALVINGS`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct SignBudget;

/// **The sign of `φ` over pieces, read on a refined hull.** `φ` shares
/// its sign with `h` (the weights are positive), so each piece's `h`
/// coefficients are read. A piece whose hull straddles zero is halved
/// ([`restrict_segment`]), spending one of `budget`, and its halves are read.
/// Each half is cut from the row it halves.
///
/// - `Some`: every piece reads one-signed, all of one sign.
/// - `None` (in band): two pieces read opposite signs, a hull is
///   refused, or a straddling piece's halves' hull is no narrower than
///   its own (the arithmetic's floor there).
///
/// The pieces as given are all read before any is halved, so two of
/// opposite sign read `None` in any order.
///
/// A refinement over enclosures, not an agreeing ladder
/// (`geom_core::ladder::climb_agreeing`): no hull is a band decision, and
/// a piece that straddles is halved and read again, not kept. Which
/// refusal surfaces can depend on the order the pieces are read, and no
/// outcome rests on which.
///
/// # Errors
///
/// [`SignBudget`] where a halving is due with `budget` spent.
fn refined_sign(
    pieces: Vec<Vec<Interval>>,
    budget: &mut usize,
) -> Result<Option<bool>, SignBudget> {
    let signs: Vec<Option<bool>> = pieces.iter().map(|c| sign(hull(c))).collect();
    if signs.contains(&Some(true)) && signs.contains(&Some(false)) {
        return Ok(None);
    }
    let mut found = signs.iter().find_map(|s| *s);
    let unread: Vec<Vec<Interval>> = pieces
        .into_iter()
        .zip(signs)
        .filter_map(|(piece, read)| read.is_none().then_some(piece))
        .collect();
    let mut reads = Budget::implied_by_halvings(unread.len(), *budget);
    let walked = bisect_within(unread, &mut reads, |c| {
        let h = hull(&c);
        if let Some(s) = sign(h) {
            if found.is_some_and(|f| f != s) {
                return Step::Stop(Ok(None));
            }
            found = Some(s);
            return Step::Settled;
        }
        let before = Certification::width(h);
        if before.is_nan() {
            return Step::Stop(Ok(None));
        }
        if *budget == 0 {
            return Step::Stop(Err(SignBudget));
        }
        *budget -= 1;
        let (left, right) = (
            restrict_segment(&c, (0.0, 1.0), (0.0, 0.5)),
            restrict_segment(&c, (0.0, 1.0), (0.5, 1.0)),
        );
        if Certification::width(Interval::hull(hull(&left), hull(&right))) >= before {
            return Step::Stop(Ok(None));
        }
        Step::Halve([left, right])
    });
    match walked {
        Ok(Some(read)) => read,
        Ok(None) => Ok(found),
        Err(Exhausted) => unreachable!("a sign read spends its halvings before its reads"),
    }
}

/// **A side's plane distance, read as [`boundary_section`] reads it**,
/// over any stretch of the side: the side's Bernstein pieces
/// ([`Pieces::enclosed`], the arithmetic [`boundary_section`] reads a
/// whole side by), cut to the stretch. Limb 3's side arm reads a side
/// through it, so the two doors read one input.
pub(crate) struct SectionReader {
    pieces: Pieces,
}

impl SectionReader {
    /// The reader of a curve given by its parts, its control points
    /// enclosed, against the partner's form ([`Pieces::implicit_enclosed`]);
    /// `None` where the composite does not certify.
    pub(crate) fn implicit_enclosed(
        knots: &geom_core::spline::KnotVector,
        control: &[[Interval; 3]],
        weights: &[f64],
        form: &ImplicitForm,
    ) -> Option<Self> {
        Pieces::implicit_enclosed(knots, control, weights, form).map(|pieces| Self { pieces })
    }

    /// An upper bound in metres on the distance from the partner of the
    /// stretch `[a, b]` of the curve ([`Pieces::metres_over`]).
    pub(crate) fn metres(&self, (a, b): (f64, f64)) -> f64 {
        self.pieces.metres_over(a, b)
    }

    /// Whether `φ` is the plane's distance read by its origin and normal,
    /// whose slope per metre is a sine, never above 1.
    pub(crate) fn is_distance(&self) -> bool {
        self.pieces.scale.is_none()
    }

    /// The stretch `[a, b]` of the curve: its pieces cut to it.
    pub(crate) fn stretch(&self, (a, b): (f64, f64)) -> Stretch {
        Stretch {
            pieces: self.pieces.over(a, b),
            lift: self.pieces.lift,
        }
    }

    /// The plane distance `φ` over the stretch `[a, b]` of the curve,
    /// enclosed.
    pub(crate) fn over(&self, t: (f64, f64)) -> Interval {
        self.stretch(t).distance()
    }
}

/// A stretch of a curve, as the Bernstein coefficients of `h` and `W`
/// over its pieces cut to it ([`SectionReader::stretch`]).
pub(crate) struct Stretch {
    pieces: Vec<(Vec<Interval>, Vec<Interval>)>,
    /// The stored partner's `φ` less the one read ([`Pieces`]'s).
    lift: Interval,
}

impl Stretch {
    /// The plane distance `φ` over the stretch, enclosed as
    /// [`Pieces::distance`] encloses the whole curve's.
    pub(crate) fn distance(&self) -> Interval {
        ratio_hull(self.pieces.iter().map(|(hc, wc)| (hc, wc)))
    }

    /// The sign of `φ` over the stretch, read on its refined hull as
    /// [`boundary_section`] reads a whole side's, spending `budget`'s
    /// halvings.
    ///
    /// # Errors
    ///
    /// As [`refined_sign`].
    pub(crate) fn sign(&self, budget: &mut usize) -> Result<Option<bool>, SignBudget> {
        stored_sign(
            self.pieces.iter().map(|(hc, wc)| (hc, wc)),
            self.lift,
            budget,
        )
    }
}

/// **The sign of the stored partner's `φ = h/W + lift`** over pieces
/// ([`refined_sign`] of `h + lift·W`, `W`'s coefficients positive): the
/// exact empty answer read on the stored partner, not on the one read
/// at its pivot ([`ImplicitForm::lifted`]).
fn stored_sign<'p>(
    pieces: impl Iterator<Item = (&'p Vec<Interval>, &'p Vec<Interval>)>,
    lift: Interval,
    budget: &mut usize,
) -> Result<Option<bool>, SignBudget> {
    refined_sign(
        pieces
            .map(|(hc, wc)| hc.iter().zip(wc).map(|(&h, &w)| h + lift * w).collect())
            .collect(),
        budget,
    )
}

/// The hull of a coefficient list.
fn hull(c: &[Interval]) -> Interval {
    c.iter()
        .copied()
        .reduce(Interval::hull)
        .unwrap_or_else(Interval::refused)
}

/// Whether an enclosure is certified and one-signed.
pub(crate) fn one_signed(i: Interval) -> bool {
    sign(i).is_some()
}

/// The sign of a certified enclosure clear of zero: `Some(true)` above
/// it.
pub(crate) fn sign(i: Interval) -> Option<bool> {
    i.ends().filter(|i| i.mig() > 0.0).map(|i| i.lo() > 0.0)
}

/// The largest magnitude in a certified enclosure; `NaN` for a refused
/// one.
pub(crate) fn magnitude(i: Interval) -> f64 {
    i.ends().map_or(f64::NAN, Ends::mag)
}

/// The magnitude of a certified enclosure, enclosed; refused for a refused
/// one.
fn size(i: Interval) -> Interval {
    i.ends()
        .map_or_else(<Interval as Certification>::refused, |e| {
            Interval::from_bounds(e.mig(), e.mag())
        })
}

/// **Plane × one NURBS curve**: whether the curve lies in the plane
/// (`On`), or where it crosses it (module docs).
///
/// `plane` is the plane's frame: its normal and origin are read as every
/// certified partner read takes a stored frame, the enclosure of its
/// polar factor ([`super::residual::certified_frame`]).
/// `speed` is a certified sup of the curve's speed `‖C′‖`, which
/// crosses `floor_meters` into the curve's parameter; `arm` is the lever
/// arm a crossing's slope is levered by, in metres.
///
/// # Errors
///
/// [`SsiError::FloorUnresolvable`] for a floor the curve's domain
/// cannot resolve at that speed; [`SsiError::BoundaryGraze`] (with no
/// side named) where the plane grazes the curve away from its ends;
/// [`SsiError::Escalated`] naming
/// [`super::TraceDecision::BoundarySection`] where the sup distance is
/// poisoned; [`SsiError::UnsupportedCertificate`] for a curve whose
/// Bernstein form the knot algebra refuses (unreachable for a validated
/// curve); [`SsiError::CellBudget`] for the roots' cells;
/// [`SsiError::SideSignBudget`] (with no side named) where the curve's
/// sign along it is not resolved within its halvings.
pub fn boundary_section(
    curve: &NurbsCurve3<f64>,
    plane: &geom::Frame<f64>,
    speed: SupSpeed<f64>,
    floor_meters: f64,
    arm: f64,
    band: Band,
) -> Result<BoundarySection, SsiError> {
    section_within(
        (curve, plane),
        speed,
        (floor_meters, arm, band),
        SIDE_SIGN_HALVINGS,
    )
}

/// [`boundary_section`] of an implicit partner: `φ` the partner's form
/// along the curve ([`Pieces::implicit`]), its sup read against the band
/// as a ceiling in metres and each root's slope over `‖∇f‖` (module docs
/// of [`super::residual`]); everything else as on the plane.
///
/// # Errors
///
/// As [`boundary_section`].
pub(crate) fn implicit_section(
    curve: &NurbsCurve3<f64>,
    form: &ImplicitForm,
    speed: SupSpeed<f64>,
    floor_meters: f64,
    arm: f64,
    band: Band,
) -> Result<BoundarySection, SsiError> {
    let pieces = Pieces::implicit(curve, form).ok_or(UNSUPPORTED)?;
    read_section(
        curve,
        &pieces,
        speed,
        (floor_meters, arm, band),
        SIDE_SIGN_HALVINGS,
    )
}

/// The roots of the partner's `φ` along `curve`, whatever its sup:
/// [`implicit_section`]'s pieces, isolated to the floor.
///
/// # Errors
///
/// As [`boundary_section`].
pub(crate) fn implicit_roots(
    curve: &NurbsCurve3<f64>,
    form: &ImplicitForm,
    speed: SupSpeed<f64>,
    floor_meters: f64,
    arm: f64,
    band: Band,
) -> Result<BoundarySection, SsiError> {
    let pieces = Pieces::implicit(curve, form).ok_or(UNSUPPORTED)?;
    roots(curve, &pieces, speed, floor_meters, arm, band)
}

/// A curve whose Bernstein form the knot algebra, or the composite,
/// refused.
const UNSUPPORTED: SsiError = SsiError::UnsupportedCertificate {
    what: "a boundary curve's Bernstein form was refused by the knot algebra",
};

/// [`boundary_section`], its sign read within `halvings`.
fn section_within(
    (curve, plane): (&NurbsCurve3<f64>, &geom::Frame<f64>),
    speed: SupSpeed<f64>,
    (floor_meters, arm, band): (f64, f64, Band),
    halvings: usize,
) -> Result<BoundarySection, SsiError> {
    let pieces = Pieces::of(curve, plane).ok_or(UNSUPPORTED)?;
    read_section(curve, &pieces, speed, (floor_meters, arm, band), halvings)
}

/// The section of a curve read off its pieces, its sign within
/// `halvings`.
fn read_section(
    curve: &NurbsCurve3<f64>,
    pieces: &Pieces,
    speed: SupSpeed<f64>,
    (floor_meters, arm, band): (f64, f64, Band),
    halvings: usize,
) -> Result<BoundarySection, SsiError> {
    // ---- On: the curve's sup distance from the plane ----
    let d = pieces.distance();
    let sup = magnitude(d);
    let on = |zero: bool| -> Result<BoundarySection, SsiError> {
        Ok(BoundarySection::On {
            sup,
            zero,
            side_of_plane: pieces.sign(&mut { halvings }).map_err(|SignBudget| {
                SsiError::SideSignBudget {
                    side: None,
                    halvings,
                }
            })?,
        })
    };
    let metres = pieces.distance_metres(band);
    match decide(BoundaryRead::OnPartner, Margin::of(metres), band) {
        Ok(Sign::Positive) => {}
        Ok(Sign::Zero | Sign::Negative) => return on(true),
        // In band: the curve lies within the band's reach of the plane,
        // and the caller reports it as a region, not a crossing.
        Err(_) if metres.ends().is_some_and(|m| m.hi() < band.escalate()) => {
            return on(false);
        }
        // Refused, or on the band's outer edge: neither a curve past it nor
        // one within its reach.
        Err(cause) => return Err(super::TraceDecision::BoundarySection.escalated(cause.erased())),
    }

    roots(curve, pieces, speed, floor_meters, arm, band)
}

/// The roots, to the floor ([`implicit_roots`]).
fn roots(
    curve: &NurbsCurve3<f64>,
    pieces: &Pieces,
    speed: SupSpeed<f64>,
    floor_meters: f64,
    arm: f64,
    band: Band,
) -> Result<BoundarySection, SsiError> {
    let (t0, t1) = curve.domain();
    let root = ParamSpan { t: (t0, t1) };
    let floor = SweepFloor::section(root, floor_meters, speed)?;
    let cells = isolate_section(floor, |cell| {
        let over = pieces.over(cell.t.0, cell.t.1);
        Ok(!over.is_empty() && over.iter().all(|(h, _)| one_signed(hull(h))))
    })?;
    // Contiguous survivors are one cluster: a root on a cell's end
    // survives in both cells beside it.
    let mut clusters: Vec<(f64, f64)> = Vec::new();
    for c in cells {
        match clusters.last_mut() {
            Some(last) if last.1 == c.t.0 => last.1 = c.t.1,
            _ => clusters.push(c.t),
        }
    }
    let (mut interior, mut at_start, mut at_end) = (Vec::new(), None, None);
    for (a, b) in clusters {
        let over = pieces.over(a, b);
        let dh = pieces
            .slope_over(a, b)
            .iter()
            .map(|d| hull(d))
            .reduce(Interval::hull)
            .unwrap_or_else(Interval::refused);
        let w_hi = over
            .iter()
            .map(|(_, w)| magnitude(hull(w)))
            .fold(0.0, max_bound);
        // `h` at the cluster's two ends: the first and last Bernstein
        // coefficients of the overlaps there.
        let h_a = over.first().and_then(|(h, _)| h.first().copied());
        let h_b = over.last().and_then(|(h, _)| h.last().copied());
        let rising = sign(dh);
        // At a root `h = 0`, so `dφ/dt = h′/W` there and
        // `|dφ/ds| ≥ inf|h′| / (sup W · sup‖C′‖)`.
        // A refused slope hull measured nothing: `NaN`, which
        // [`decide_crossing`] refuses where the slope is decided, rather
        // than a zero slope it would read as a graze.
        let slope = if rising.is_some() {
            let num = super::enclose::zero_free_lower_bound(dh);
            let den = Interval::point(w_hi) * Interval::point(speed.get());
            let den = magnitude(match pieces.gradient_sup() {
                Some(g) => den * Interval::point(g),
                None => den,
            });
            geom_core::interval::div_down(num, den)
        } else if dh.is_certified() {
            0.0
        } else {
            f64::NAN
        };
        let found = SectionRoot {
            bracket: (a, b),
            slope,
            rising,
        };
        if a == t0 {
            at_start = Some(found);
            continue;
        }
        if b == t1 {
            at_end = Some(found);
            continue;
        }
        // A monotone `h` whose two ends are one sign has no root here.
        if rising.is_some()
            && let (Some(ha), Some(hb)) = (h_a.and_then(sign), h_b.and_then(sign))
            && ha == hb
        {
            continue;
        }
        // question-mark: not-a-search — roots decides every cluster's crossing.
        decide_crossing(found, arm, band)?;
        interior.push(found);
    }
    Ok(BoundarySection::Roots {
        interior,
        at_start,
        at_end,
    })
}

/// A root's transversality along its curve: the slope, a sine, levered
/// by `arm` (`BoundaryRead::Crossing`). It passes on a positive sign;
/// zero or in band is a graze.
///
/// # Errors
///
/// [`SsiError::BoundaryGraze`] with no side named;
/// [`SsiError::UnsupportedCertificate`] for a refused slope, which
/// measured nothing.
pub(crate) fn decide_crossing(root: SectionRoot, arm: f64, band: Band) -> Result<(), SsiError> {
    // No root of a validated curve reaches this: its slope hull is
    // refused only from non-finite controls, and an overflow rounds to
    // a half-unbounded certified hull. The guard's row asks it directly.
    if root.slope.is_nan() {
        return Err(SsiError::UnsupportedCertificate {
            what: "a boundary curve's slope at a root has no certified bound",
        });
    }
    // Unsourced lever: `SsiDomain::extent`, a feature extent the caller names as a plain number, not read from geometry.
    let margin = Margin::levered(root.slope, geom_core::Lever::unsourced(arm));
    let Some(verdict) = band_verdict(BoundaryRead::Crossing, margin, band) else {
        return Ok(());
    };
    Err(SsiError::BoundaryGraze {
        side: None,
        bracket: root.bracket,
        verdict,
    })
}

/// A root of the partner's `φ` along `curve`, settled: the partner's residual in
/// metres along the curve ([`ImplicitForm::residual`]) settled to `tol`.
pub(crate) fn settle_implicit_root(
    curve: &NurbsCurve3<f64>,
    form: &ImplicitForm,
    bracket: (f64, f64),
    tol: f64,
) -> Option<f64> {
    settle_by(
        |t| form.residual(curve.eval(t)),
        |t| form.residual_rate(curve.eval(t), curve.deriv(t)),
        bracket,
        tol,
    )
}

/// [`settle_implicit_root`]'s safeguarded Newton on `phi`, its rate `dphi`.
fn settle_by(
    phi: impl Fn(f64) -> f64,
    dphi: impl Fn(f64) -> f64,
    bracket: (f64, f64),
    tol: f64,
) -> Option<f64> {
    let (mut lo, mut hi) = bracket;
    let (mut f_lo, f_hi) = (phi(lo), phi(hi));
    if !(f_lo.is_finite() && f_hi.is_finite()) {
        return Some(f64::NAN);
    }
    // The end nearer the plane, when an end already settles.
    for (t, f) in [(lo, f_lo), (hi, f_hi)] {
        if f.abs() <= tol {
            return Some(t);
        }
    }
    let mut t = geom::mid_param(lo, hi);
    for _ in 0..SECTION_SETTLE_ITERS {
        let f = phi(t);
        if !f.is_finite() {
            return Some(f64::NAN);
        }
        if f.abs() <= tol {
            return Some(t);
        }
        // Keep the sign change bracketed where there is one.
        if (f < 0.0) == (f_lo < 0.0) {
            lo = t;
            f_lo = f;
        } else {
            hi = t;
        }
        let df = dphi(t);
        let newton = t - f / df;
        t = if newton.is_finite() && newton > lo && newton < hi {
            newton
        } else {
            geom::mid_param(lo, hi)
        };
    }
    (phi(t).abs() <= tol).then_some(t)
}

/// The fixed iteration count of [`settle_by`] (D9): enough bisections
/// to cut any `f64` bracket to adjacent floats.
const SECTION_SETTLE_ITERS: usize = 128;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod tests {
    use geom::NurbsCurve3;

    use geom_core::interval::certification::Certification as _;
    use geom_core::spline::KnotVector;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Band, Interval, Point3, SupSpeed, Vec3};

    use super::{BoundarySection, SIDE_SIGN_HALVINGS, SignBudget, SsiError, refined_sign};

    /// **A curve's distance from a cone or a torus is its own**, on
    /// quarter circles of known offset `d` about the axis: up both nappes
    /// of a cone and near its apex, and round the tube of a ring torus,
    /// each to either side of the surface. The reading is never under `d`,
    /// and over it by no more than the form's rounding and `O(d/y)` of it,
    /// `y` the size [`ImplicitForm::foot_metres`] reads it against.
    /// Red against a distance read over the circle's control box alone, two
    /// to fourteen times over here.
    #[test]
    fn a_circle_reads_its_own_distance_from_a_cone_and_a_torus() {
        use geom::Surface;
        let upright = geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
        // The quarter circle about `z` of radius `r` at height `z`.
        let quarter = |r: f64, z: f64| {
            let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
            let p = |x: f64, y: f64| Point3::new(r * x, r * y, z);
            let weights = vec![1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0];
            NurbsCurve3::new(knots, vec![p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)], weights).unwrap()
        };
        let read = |partner: &Surface<f64>, curve: &NurbsCurve3<f64>| {
            let form = super::ImplicitForm::of(partner).unwrap();
            let pieces = super::Pieces::implicit(curve, &form).unwrap();
            pieces.distance_metres(Band::new(1e-9, 1e-8).unwrap())
        };
        // `d` itself is off by the rounding of the circle's own numbers.
        let holds = |what: String, read: Interval, d: f64| {
            let (d, round) = (d.abs(), 1e-15);
            let slack = d * 1e-3 + 2e-14;
            assert!(
                geom_core::Bounds::ends(read).is_some_and(|read| {
                    (d - slack..=d + round).contains(&read.lo())
                        && (d - round..=d + slack).contains(&read.hi())
                }),
                "{what}: read {read:?}, {d:e} off"
            );
        };
        let (alpha, major, minor) = (0.5_f64, 1.0, 0.1);
        let cone = Surface::Cone {
            frame: upright,
            half_angle: geom::HalfAngle::fixture(alpha),
        };
        let torus = Surface::Torus {
            frame: upright,
            ring: geom::RingTorus::fixture(major, minor, geom_core::Tol::witness()),
        };
        for d in [1e-6, -1e-6, 1e-9, -1e-9, 1e-12, -1e-12] {
            for along in [-1.0_f64, 0.05, 0.4, 1.0] {
                // Off the generator at `|along|` from the apex.
                let (sin, cos) = alpha.sin_cos();
                let r = along.abs() * sin + d * cos;
                let z = (along.abs() * cos - d * sin) * along.signum();
                let got = read(&cone, &quarter(r, z));
                holds(format!("the cone {along} up"), got, d);
            }
            for turn in 0..8 {
                let (sin, cos) = (f64::from(turn) * core::f64::consts::FRAC_PI_4).sin_cos();
                let from_core = minor + d;
                let got = read(&torus, &quarter(major + from_core * cos, from_core * sin));
                holds(format!("the torus at {turn}/8"), got, d);
            }
        }
    }

    /// **A side level with a cone's apex is decided on both sides of the
    /// band**, though the gauge is zero all along it. Quarter circles about
    /// the axis at the apex's height, each point `d` from the cone: within
    /// ε it is on the partner, in band it is near it, and past the band it
    /// is searched for roots, as is a straight side level with the apex a
    /// metre off. A side parallel to a generator, `d` off it, passes that
    /// level somewhere along it: it is on the cone or near it up to 9.9 ε,
    /// on either side of the cone, and never past the band's edge. Red
    /// against a bound below read at the foot alone, which shows no such side
    /// past the band; against either bound read over the whole side's hull,
    /// which holds the apex's level and the side's far ends at once; and
    /// against the form cut from the whole side's, whose rounding beside the
    /// apex is more than its value.
    #[test]
    fn a_side_level_with_the_apex_is_decided_on_both_sides_of_the_band() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let alpha = 0.5_f64;
        let cone = geom::Surface::Cone {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            half_angle: geom::HalfAngle::fixture(alpha),
        };
        let form = super::ImplicitForm::of(&cone).unwrap();
        let read = |curve: &NurbsCurve3<f64>, size: f64| {
            let speed = SupSpeed::new(4.0 * size);
            super::implicit_section(curve, &form, speed, 1e-3 * size, 1.0, band)
        };
        let level = |d: f64| {
            let r = d / alpha.cos();
            let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
            let p = |x: f64, y: f64| Point3::new(r * x, r * y, 0.0);
            let weights = vec![1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0];
            let net = vec![p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)];
            read(&NurbsCurve3::new(knots, net, weights).unwrap(), r)
        };
        let on = |k: f64| match level(k * band.zero()) {
            Ok(BoundarySection::On { zero, .. }) => Some(zero),
            other => panic!("{k} ε off: {other:?}"),
        };
        assert_eq!((on(0.5), on(0.95)), (Some(true), Some(true)), "within ε");
        assert_eq!((on(1.1), on(9.0)), (Some(false), Some(false)), "in band");
        let none = |what: &str, got: Result<BoundarySection, SsiError>| match &got {
            Ok(BoundarySection::Roots {
                interior,
                at_start: None,
                at_end: None,
            }) if interior.is_empty() => {}
            _ => panic!("{what}: {got:?}"),
        };
        none("11 ε off", level(11.0 * band.zero()));
        let along = |d: f64| {
            let (sin, cos) = alpha.sin_cos();
            let p = |s: f64| Point3::new(d * cos + s * sin, 0.0, s * cos - d * sin);
            let knots = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
            read(
                &NurbsCurve3::new(knots, vec![p(-0.7), p(1.0)], vec![1.0; 2]).unwrap(),
                1.0,
            )
        };
        for k in [0.3, 0.5, 0.95, 1.1, 3.0, 9.0, 9.9, -0.3, -0.95, -3.0, -9.9] {
            match along(k * band.zero()) {
                // Within ε the side may be read as near: the bounds are not
                // closed on the band's inner edge.
                Ok(BoundarySection::On { zero, .. }) => assert!(!zero || k.abs() < 1.0, "{k} ε"),
                other => panic!("{k} ε off a generator: {other:?}"),
            }
        }
        // Past the band the search for roots reads a graze at the apex.
        let past = along(10.1 * band.zero());
        assert!(!matches!(past, Ok(BoundarySection::On { .. })), "{past:?}");
    }

    /// **A side on the band's outer edge is refused, and just off it is
    /// answered.** An arched side over a plane, highest `k` ε off it a third
    /// of the way along, where no halving puts a point: at 9.9 it is in
    /// band, at 10.1 a point of it is past the band and it is searched for
    /// roots, and on 10 to its rounding the halving ends with the edge
    /// between the bounds, so it refuses with that enclosure. Red where the
    /// bound above alone puts a side past the band.
    #[test]
    fn a_side_on_the_bands_outer_edge_refuses() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let plane = geom::Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
        };
        let form = super::ImplicitForm::of(&plane).unwrap();
        let read = |k: f64| {
            let h = k * band.zero();
            let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
            let net = vec![
                Point3::new(0.0, 0.0, 0.75 * h),
                Point3::new(0.5, 0.0, 1.5 * h),
                Point3::new(1.0, 0.0, 0.0),
            ];
            let side = NurbsCurve3::new(knots, net, vec![1.0; 3]).unwrap();
            super::implicit_section(&side, &form, SupSpeed::new(2.0), 1e-3, 1.0, band)
        };
        let near = read(9.9);
        assert!(
            matches!(near, Ok(BoundarySection::On { zero: false, .. })),
            "{near:?}"
        );
        let past = read(10.1);
        assert!(
            matches!(past, Ok(BoundarySection::Roots { .. })),
            "{past:?}"
        );
        let Err(SsiError::Escalated { cause, .. }) = read(10.0 * (1.0 + 1e-13)) else {
            panic!("on the edge: {:?}", read(10.0 * (1.0 + 1e-13)));
        };
        let geom_core::ErrorTextReading::Enclosure { lo, hi } =
            cause.margin.diagnostic_f64_for_error_text()
        else {
            panic!("the distance was not read: {cause:?}");
        };
        assert!(
            lo < band.escalate() && band.escalate() <= hi,
            "[{lo:e}, {hi:e}]"
        );
        assert!(hi - lo < 1e-8 * band.escalate(), "[{lo:e}, {hi:e}]");
    }

    /// **A side just off the band's outer edge is answered on both sides of
    /// a sharply curved partner**: quarter circles about a cylinder of
    /// radius 1 mm at ε 1e-6, 9.9 and 10.1 ε outside it and inside it, where
    /// the two roots of its form part by a hundredth of the distance.
    #[test]
    fn a_side_off_the_bands_edge_is_answered_outside_and_inside_a_thin_cylinder() {
        let band = Band::new(1e-6, 1e-5).unwrap();
        let radius = 1e-3;
        let frame = geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
        let cylinder = geom::Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        };
        let form = super::ImplicitForm::of(&cylinder).unwrap();
        for side in [1.0, -1.0] {
            let read = |k: f64| {
                let r = radius + side * k * band.zero();
                let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
                let p = |x: f64, y: f64| Point3::new(r * x, r * y, 0.0);
                let weights = vec![1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0];
                let net = vec![p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)];
                let circle = NurbsCurve3::new(knots, net, weights).unwrap();
                super::implicit_section(&circle, &form, SupSpeed::new(4.0 * r), 1e-6, 1.0, band)
            };
            let near = read(9.9);
            assert!(
                matches!(near, Ok(BoundarySection::On { zero: false, .. })),
                "{side}: {near:?}"
            );
            let past = read(10.1);
            assert!(
                matches!(&past, Ok(roots) if roots.is_rootless()),
                "{side}: {past:?}"
            );
        }
    }

    /// **So is a circle about a cone beside its apex**: 9.9 and 10.1 ε
    /// inside it and outside it, a micrometre above the apex at ε 1e-9.
    #[test]
    fn a_side_off_the_bands_edge_is_answered_beside_a_cones_apex() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let (alpha, z) = (0.5_f64, 1e-6);
        let cone = geom::Surface::Cone {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x()),
            half_angle: geom::HalfAngle::fixture(alpha),
        };
        let form = super::ImplicitForm::of(&cone).unwrap();
        for side in [1.0, -1.0] {
            let read = |k: f64| {
                let r = z * alpha.tan() + side * k * band.zero() / alpha.cos();
                let knots = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
                let p = |x: f64, y: f64| Point3::new(r * x, r * y, z);
                let weights = vec![1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0];
                let net = vec![p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)];
                let circle = NurbsCurve3::new(knots, net, weights).unwrap();
                super::implicit_section(&circle, &form, SupSpeed::new(4.0 * r), 1e-9, 1.0, band)
            };
            let near = read(9.9);
            assert!(
                matches!(near, Ok(BoundarySection::On { zero: false, .. })),
                "{side}: {near:?}"
            );
            let past = read(10.1);
            assert!(
                matches!(&past, Ok(roots) if roots.is_rootless()),
                "{side}: {past:?}"
            );
        }
    }

    /// **A stretch over two pieces is as far as its farthest**: a side 0.2 ε
    /// off a cylinder along its first piece and rising to 3 ε over its
    /// second. Limb 3 reads the first within ε and the whole not. Red where
    /// the pieces' bounds are joined by the least, and where limb 3 takes a
    /// stretch without asking its distance.
    #[test]
    fn a_stretch_over_two_pieces_is_as_far_as_its_farthest() {
        use crate::ssi::boundary::{Reading, read_stretch_by};
        use crate::ssi::exhaust::UvRect;
        use crate::ssi::{ChartAxis, ChartEnd, ChartSide};
        let eps = 1e-9;
        let frame = geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
        let cylinder = geom::Surface::Cylinder {
            frame,
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let form = super::ImplicitForm::of(&cylinder).unwrap();
        let knots = KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1).unwrap();
        let control = [(0.2, 0.0), (0.2, 0.5), (3.0, 1.0)]
            .map(|(k, z)| [1.0 + k * eps, 0.0, z].map(geom_core::Interval::point));
        let reader =
            super::SectionReader::implicit_enclosed(&knots, &control, &[1.0; 3], &form).unwrap();
        let far = reader.metres((0.0, 1.0));
        assert!((2.99 * eps..3.01 * eps).contains(&far), "{far:e}");
        let side = ChartSide {
            fixed: ChartAxis::U,
            end: ChartEnd::Low,
        };
        let read = |v: (f64, f64)| {
            let r = UvRect { u: (0.0, 1.0), v };
            read_stretch_by(&reader, (side, r), eps)
        };
        assert!(matches!(read((0.0, 0.5)), Reading::Within(_)));
        assert_eq!(read((0.0, 1.0)), Reading::Unread);
    }

    /// **A gauged form is not read without its gauge**: the cone's and the
    /// torus's distance has no bound from the rows of `φ` alone.
    #[test]
    fn a_gauged_form_reads_no_foot_without_its_gauge() {
        let frame = || geom::Frame::new(Point3::new(0.0, 0.0, 0.0), Vec3::unit_z(), Vec3::unit_x());
        let cone = geom::Surface::Cone {
            frame: frame(),
            half_angle: geom::HalfAngle::fixture(0.5),
        };
        let sphere = geom::Surface::Sphere {
            frame: frame(),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let foot = |surface: &geom::Surface<f64>| {
            let one = [Interval::point(1.0)];
            let scale = super::Scale {
                form: super::ImplicitForm::of(surface).unwrap(),
                hull: Vec3::new(one[0], one[0], one[0]),
                points: Vec::new(),
            };
            scale.foot((&one, &one), None)
        };
        assert_eq!(foot(&cone), (0.0, None));
        assert!(foot(&sphere).1.is_some());
    }

    /// **A refused slope is no graze.** A root whose slope hull was
    /// refused (`NaN`) refuses typed where the slope is decided; a zero
    /// slope, which was measured, is still a graze.
    #[test]
    fn a_refused_slope_refuses_where_the_crossing_is_decided() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let root = |slope| super::SectionRoot {
            bracket: (0.25, 0.5),
            slope,
            rising: None,
        };
        let refused = super::decide_crossing(root(f64::NAN), 1.0, band);
        assert!(
            matches!(refused, Err(SsiError::UnsupportedCertificate { .. })),
            "{refused:?}"
        );
        let zero = super::decide_crossing(root(0.0), 1.0, band);
        assert!(
            matches!(zero, Err(SsiError::BoundaryGraze { .. })),
            "{zero:?}"
        );
    }

    /// **The boundary section reads its plane on the polar factor**
    /// (decision 1, PR 7131), the carrier the `Interval` lift reads: a
    /// segment between two points a near-graze `≤ 1e-12` off a tilted
    /// plane 10 to 20 km out along its seam, on 4,096 frames placed out to
    /// 10 km. The section's `h` at each control point holds the point's
    /// double-double height over the polar plane
    /// ([`crate::ssi::residual::polar_truth`]). Red under the stored
    /// origin and normal lifted as points (the old `Pieces::of`; first at
    /// draw 36), and under that normal renormalized at the scalar (draw
    /// 104).
    #[test]
    fn the_boundary_section_reads_its_plane_on_the_polar_factor() {
        use crate::ssi::residual::polar_truth::{height, holds, poses};
        for (n, (frame, p)) in poses(4096, 1e4).into_iter().enumerate() {
            let q = p + frame.v_ref() * 1e3;
            let segment = NurbsCurve3::new(
                KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
                vec![p, q],
                vec![1.0, 1.0],
            )
            .unwrap();
            let pieces = super::Pieces::of(&segment, &frame).unwrap();
            let (_, h, _) = &pieces.pieces[0];
            for (k, c) in [p, q].into_iter().enumerate() {
                assert!(
                    holds(h[k], height(&frame, c)),
                    "draw {n}, control {k}: {:?} misses the polar truth",
                    h[k]
                );
            }
        }
    }

    /// One Bézier piece of `h`.
    fn piece(c: &[f64]) -> Vec<Interval> {
        c.iter().map(|&x| Interval::from_certified(x)).collect()
    }

    fn read(pieces: Vec<Vec<Interval>>) -> Result<Option<bool>, SignBudget> {
        refined_sign(pieces, &mut SIDE_SIGN_HALVINGS.clone())
    }

    /// `(P, −N, P)` with `P > N`: its hull holds `−N`, but `φ ≥ (P − N)/2`
    /// and one halving makes both halves one-signed.
    const P: f64 = 0.6e-9;
    const N: f64 = 0.2e-9;

    /// **A loose hull clear of zero reads its sign.** `m` pieces each
    /// `(P, −N, P)`, and mirrored. Red under no subdivision (`None`) and
    /// under the stop on one-signed removed (the budget refuses).
    #[test]
    fn a_loose_hull_clear_of_zero_reads_its_sign() {
        for (p, n) in [(P, N), (0.9e-9, 0.5e-9)] {
            for m in [1, 64, 1024] {
                let up = read(vec![piece(&[p, -n, p]); m]);
                assert_eq!(up, Ok(Some(true)), "(P, −N, P) = ({p:e}, {n:e}) × {m}");
                let down = read(vec![piece(&[-p, n, -p]); m]);
                assert_eq!(down, Ok(Some(false)), "(−P, N, −P) × {m}");
            }
        }
    }

    /// **A hull holding a zero of `φ` reads in band, not signed.** A
    /// linear piece through zero, a quadratic with two zeros, and a flush
    /// piece `h ≡ 0`: each reads `None` once a piece's halves stop
    /// narrowing it. Red under that stop removed: the pieces about the
    /// zero never turn one-signed, and the budget refuses.
    #[test]
    fn a_hull_holding_a_zero_of_phi_reads_in_band() {
        let e = 1e-9;
        for c in [
            vec![-0.5 * e, 0.5 * e],
            vec![0.3 * e, -0.5 * e, 0.3 * e],
            vec![0.0; 3],
        ] {
            assert_eq!(read(vec![piece(&c)]), Ok(None), "{c:?}");
        }
    }

    /// **A refused hull reads in band.** A piece one of whose
    /// coefficients is refused has no sign to read and no width to halve.
    /// Red under the refused stop removed: the halves stay refused, and
    /// the budget refuses.
    #[test]
    fn a_refused_hull_reads_in_band() {
        let c = vec![
            Interval::from_certified(P),
            Interval::refused(),
            Interval::from_certified(P),
        ];
        assert_eq!(read(vec![c]), Ok(None));
    }

    /// **Pieces of two signs read no sign, in either order**, whether
    /// they read one-signed as given or only once halved. Red under the
    /// opposite-sign stop removed (the last sign read wins) and, for the
    /// pieces as given, under it read only as they are reached: a piece
    /// that would spend the budget before the opposite one then refuses
    /// in one order and not the other.
    #[test]
    fn pieces_of_two_signs_read_no_sign_in_either_order() {
        let e = 1e-9;
        let rows = [
            ("as given", piece(&[e, e]), piece(&[-e, -e])),
            ("once halved", piece(&[P, -N, P]), piece(&[-P, N, -P])),
        ];
        for (at, a, b) in rows {
            assert_eq!(read(vec![a.clone(), b.clone()]), Ok(None), "{at}");
            assert_eq!(read(vec![b, a]), Ok(None), "{at}, reversed");
        }
        let costly = vec![piece(&[P, -N, P]); 4];
        let mut forward = costly.clone();
        forward.push(piece(&[-e, -e]));
        let mut reversed = vec![piece(&[-e, -e])];
        reversed.extend(costly);
        for (at, pieces) in [("forward", forward), ("reversed", reversed)] {
            assert_eq!(
                refined_sign(pieces, &mut 2),
                Ok(None),
                "{at}, budget 2 of 4"
            );
        }
    }

    /// **A sign a few ulps of the row clear of zero reads on halves of
    /// halves.** `(a, −b, c)` with `b² < a·c` in exact arithmetic, so `h`
    /// is positive with its least value near `9.4e−18`, about `2⁻⁵⁵·⁵` of
    /// the `0.49` row, and mirrored. Red under each half cut from the piece's own
    /// row rather than from the half it halves: the halves about the
    /// minimum then carry the whole row's rounding, and read `None`.
    #[test]
    fn a_sign_at_the_rows_floor_reads_on_halves_of_halves() {
        let row = [0.489_999_999_999_999_94, -0.21, 0.090_000_000_000_000_02];
        assert_eq!(read(vec![piece(&row)]), Ok(Some(true)), "{row:?}");
        let mirrored = row.map(|x| -x);
        assert_eq!(
            read(vec![piece(&mirrored)]),
            Ok(Some(false)),
            "{mirrored:?}"
        );
    }

    /// **The budget counts halvings, and only halvings.** `m` loose
    /// pieces spend one halving each: a budget of `m` reads their sign,
    /// `m − 1` refuses. Pieces one-signed as given spend none, however
    /// many. Red under the budget check removed, or charged per piece
    /// read.
    #[test]
    fn the_sign_spends_one_halving_per_piece_halved() {
        let m = 64;
        let loose = vec![piece(&[P, -N, P]); m];
        assert_eq!(refined_sign(loose.clone(), &mut { m }), Ok(Some(true)));
        assert_eq!(refined_sign(loose, &mut (m - 1)), Err(SignBudget));
        let tight = vec![piece(&[P, P, P]); 4 * m];
        assert_eq!(refined_sign(tight, &mut 0), Ok(Some(true)));
    }

    /// `(0, y, h(y))` over `m` C0 quadratic spans of `y ∈ [0, 1]`, each
    /// `(P, −N, P)` in `h`: the side of a loose wall, against `z = 0`.
    fn loose_side(m: u32) -> NurbsCurve3<f64> {
        let mut kv = vec![0.0, 0.0, 0.0];
        for i in 1..m {
            let t = f64::from(i) / f64::from(m);
            kv.extend([t, t]);
        }
        kv.extend([1.0, 1.0, 1.0]);
        let n = 2 * m + 1;
        let control = (0..n)
            .map(|j| {
                let h = if j % 2 == 0 { P } else { -N };
                Point3::new(0.0, f64::from(j) / f64::from(n - 1), h)
            })
            .collect();
        NurbsCurve3::new(
            KnotVector::clamped(kv, 2).unwrap(),
            control,
            vec![1.0; n as usize],
        )
        .unwrap()
    }

    /// **The boundary section reads a loose side's sign, and refuses one
    /// it cannot resolve within its halvings.** The side spends one
    /// halving per span: with as many it is `On` above the plane; with one
    /// fewer it refuses [`SsiError::SideSignBudget`]. Red under the
    /// refusal swallowed (read as no sign).
    #[test]
    fn the_boundary_section_refuses_a_sign_past_its_halvings() {
        let m = 16;
        let side = loose_side(m);
        let band = Band::new(1e-9, 1e-8).unwrap();
        let read = |halvings| {
            super::section_within(
                (
                    &side,
                    &geom::Frame::new(
                        Point3::new(0.0, 0.0, 0.0),
                        Vec3::new(0.0, 0.0, 1.0),
                        Vec3::new(1.0, 0.0, 0.0),
                    ),
                ),
                SupSpeed::new(1.0),
                (1e-9, 1.0, band),
                halvings,
            )
        };
        assert!(
            matches!(
                read(m as usize),
                Ok(BoundarySection::On {
                    side_of_plane: Some(true),
                    ..
                })
            ),
            "{:?}",
            read(m as usize)
        );
        assert!(
            matches!(
                read(m as usize - 1),
                Err(SsiError::SideSignBudget {
                    side: None,
                    halvings
                }) if halvings == m as usize - 1
            ),
            "{:?}",
            read(m as usize - 1)
        );
    }

    /// **A weight spread that a rescale would lose bits of is read as
    /// described.** Carrying `4` to one scales the smallest subnormal
    /// beside it to zero, which would make `W` vanish at the curve's
    /// end; the net's own weights reach the pieces instead.
    #[test]
    fn a_lossy_weight_spread_is_not_rescaled() {
        let kv = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
        let control =
            [[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [2.0, 0.0, 0.0]].map(|c| c.map(Interval::point));
        let tiny = f64::from_bits(1);
        let origin = [0.0, -1.0, 0.0].map(Interval::point);
        let normal = [0.0, 1.0, 0.0].map(Interval::point);
        let pieces =
            super::Pieces::enclosed(&kv, &control, &[tiny, 4.0, tiny], (origin, normal)).unwrap();
        let w = &pieces.pieces[0].2;
        for end in [w[0], w[2]] {
            assert!(
                end.lo() == tiny && end.hi() == tiny,
                "an end weight reads {end:?}, not the described {tiny:e}"
            );
        }
    }
}
