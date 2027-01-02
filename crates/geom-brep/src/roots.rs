//! **The one shape of a root finder's answer.** Every finder that
//! reports the certified real roots of a residual along a carrier — the
//! half-angle ladder's subdivision ([`crate::half_angle`]), the depressed
//! quartic ([`crate::quartic`]), and the circle × surface doors above this
//! crate — answers `Result<Roots<T, N, C>, _>`: the value holds decided
//! answers only, and every way of not deciding is a typed refusal in the
//! `Err` ([`RootRefusal`]: a sign in band, a limit
//! ([`Unsettled`]) or a fault ([`RootFault`])). A refusal is never read as a verdict (D4): a
//! caller takes it down a path that decides the question itself, or
//! refuses in turn.
//!
//! `N` is the most roots the finder can certify, and `C` is what its
//! [`Roots::On`] arm carries: [`OnCarrier`] for a finder whose residual
//! can be a zero constant (a circle on a sphere, wall or torus), and the
//! uninhabited [`Infallible`] for one whose residual cannot, so that arm
//! needs no match and cannot be built. [`Roots::widen`] is the one bridge
//! between them.

use core::convert::Infallible;

use geom_core::{Band, Decide, Indeterminate, Margin, Real};

/// A root finder's decided answer about a residual along a carrier
/// (module docs).
#[derive(Debug, Clone, Copy)]
pub enum Roots<T, const N: usize, C = Infallible> {
    /// A certified count of zero: the carrier misses the surface, on the
    /// arc that was read (a door's wrapper reads its arc only, so a
    /// meeting off it is no meeting here).
    Miss,
    /// The residual is a zero constant along the carrier: it lies on the
    /// surface.
    On(C),
    /// A certified count of one to `N` roots.
    Certified(Found<T, N>),
}

/// One to `N` certified roots, unordered. Built only by [`Roots::of`], so
/// a count past `N` (or of none, which is [`Roots::Miss`]) cannot be
/// held, and [`Found::roots`] is the one way to read them.
#[derive(Debug, Clone, Copy)]
pub struct Found<T, const N: usize> {
    count: usize,
    roots: [T; N],
}

impl<T, const N: usize> Found<T, N> {
    /// The roots, unordered.
    pub fn roots(&self) -> &[T] {
        &self.roots[..self.count]
    }

    /// How many roots there are, one to `N`.
    pub fn count(&self) -> usize {
        self.count
    }

    /// The same count of roots, each moved by `f`.
    #[must_use]
    pub fn map(self, f: impl Fn(T) -> T) -> Self {
        Self {
            count: self.count,
            roots: self.roots.map(f),
        }
    }
}

/// [`Roots::On`]'s payload where a finder's residual can be a zero
/// constant.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct OnCarrier;

impl From<Infallible> for OnCarrier {
    fn from(never: Infallible) -> Self {
        match never {}
    }
}

impl<T: Real, const N: usize, C> Roots<T, N, C> {
    /// `roots` as a decided answer: [`Roots::Miss`] for none,
    /// [`Roots::Certified`] for one to `N`, and `None` for more than `N`,
    /// a count the finder cannot hold.
    #[must_use]
    pub fn of(roots: &[T]) -> Option<Self> {
        if roots.is_empty() {
            return Some(Self::Miss);
        }
        let count = roots.len();
        if count > N {
            return None;
        }
        let mut held = [T::zero(); N];
        held[..count].copy_from_slice(roots);
        Some(Self::Certified(Found { count, roots: held }))
    }
}

impl<T, const N: usize, C> Roots<T, N, C> {
    /// Exactly `N ≥ 1` certified roots.
    #[must_use]
    pub fn all(roots: [T; N]) -> Self {
        const { assert!(N > 0, "a certified count is at least one") };
        Self::Certified(Found { count: N, roots })
    }
}

impl<T: Real, const M: usize, C: Into<OnCarrier>> Roots<T, M, C> {
    /// The same answer in a finder's shape with room for `N ≥ M` roots
    /// and an [`OnCarrier`] arm.
    #[must_use]
    pub fn widen<const N: usize>(self) -> Roots<T, N, OnCarrier> {
        const { assert!(M <= N, "a root answer widens into no fewer roots") };
        match self {
            Self::Miss => Roots::Miss,
            Self::On(on) => Roots::On(on.into()),
            Self::Certified(found) => {
                let mut wide = [T::zero(); N];
                wide[..M].copy_from_slice(&found.roots);
                Roots::Certified(Found {
                    count: found.count,
                    roots: wide,
                })
            }
        }
    }
}

/// Why a root finder gave no decided answer about the geometry: a limit
/// of the finder at this precision, a definite reading it has no arm
/// for, or a pose it has no reading for. Never a miss, never a count,
/// and never a reading in the band's gap, which is
/// [`RootRefusal::Touch`]: this is the typed frontier.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Unsettled {
    /// A touch decided in the zero band: a double root, an extreme of
    /// the residual or a stretch of it read zero, a straddle of a value
    /// and its error, or two roots the band reads at one point. Definite,
    /// and not a crossing at any order the finder reads.
    Tangency,
    /// A meter refused: the residual's rounding, or a located root's
    /// slack, is not definitely inside the band, or a generator's own
    /// inequality did not read definite.
    Meter {
        /// The check that refused: its predicate row.
        row: geom_core::Predicate,
    },
    /// The walk ran past [`geom_core::bisect::PIECE_BUDGET`], in a reader
    /// that names no cap: one that does says [`Self::Spent`].
    Exhausted,
    /// A cap of the walk's ran out with a piece still wider than its floor,
    /// which it could still cut: the kernel's limit, and no reading of the
    /// piece. A piece at both is at its floor.
    Spent(geom_core::work::RanOut),
    /// A piece at the walk's floor whose enclosure the band cannot decide:
    /// an enclosure wider than the band, not a reading in it.
    Floor,
    /// The quartic's resolvent has no positive largest root, which its own
    /// constant term contradicts but for rounding; a legitimately small
    /// root reaches it too.
    Resolvent,
    /// The quartic's constructed roots disagree in number with the count
    /// its sign ladder certified: the ladder's discriminant carries
    /// rounding its band does not charge, which a legal far ray reaches.
    CountDisagrees {
        /// The count the sign ladder certified.
        certified: usize,
        /// The count the factorization built.
        constructed: usize,
    },
    /// A line's crossings with a torus that its quartic counts and does not
    /// part: half way between two of the quartic's roots, or past the outer
    /// ones, the line does not read on the side of the tube that the count puts
    /// it on. Its roots are off by more than half of what parts them, or the
    /// inputs' box is as wide as that.
    Unparted,
    /// A root within the band of a cone's apex, where the surface has no
    /// tangent plane.
    AtApex,
    /// The residual's form degenerates where the band reads its leading
    /// term zero (a line along a cone's generator).
    Degenerate,
    /// Nothing decides whether the span lies on the surface: the
    /// within-band reader at the kernel's limit
    /// (`PoseRefusal::KernelLimit`), as the root doors' test readers and
    /// the boolean trace read it.
    KernelLimit,
    /// A meeting within the band of a crease of a spline carrier, where
    /// it has no tangent to read a crossing by.
    Crease,
    /// A searched crossing whose place is not the same at every parameter
    /// the bracket its search closed on holds: a reading that would place
    /// it (inside a face or on its boundary, at a span's end, apart from
    /// another meeting) does not hold at every candidate, or is not read
    /// at each (at an enclosure scalar, a bracket whose ends stand apart),
    /// or the bracket's length has no bound
    /// ([`geom_core::solved::Unadmitted::Unbounded`]: a carrier whose
    /// speed has no bound). At `f64` the bracket is a float step or a
    /// few for a steep crossing, and for a ring composite's shallow one
    /// about twice the band over the sine, which can reach an end or a
    /// boundary; at an enclosure scalar it spans the members' crossings.
    /// A line's crossing of a torus is refused so where no stretch of the line
    /// is shown to hold it at every member of the inputs' box
    /// ([`crate::curve_face::line_quadric::line_torus_roots`]).
    Reach,
}

impl Unsettled {
    /// **The one sentence this refusal is rendered by**: what the finder
    /// met, in words.
    #[must_use]
    pub const fn sentence(self) -> &'static str {
        match self {
            Self::Tangency => "a double root",
            Self::Meter { .. } => "a residual the band cannot meter",
            Self::Exhausted => "the walk ran past its piece budget",
            Self::Spent(_) => "the walk ran out of the pieces or the halvings it may read",
            Self::Floor => "a piece at the walk's floor the band does not read past",
            Self::Resolvent => "a resolvent with no positive root",
            Self::CountDisagrees { .. } => "the built roots disagree with the certified count",
            Self::Unparted => "crossings that the quartic counts and its roots do not part",
            Self::AtApex => "a root at a cone's apex",
            Self::Degenerate => "a residual whose leading term vanishes",
            Self::KernelLimit => "a carrier the kernel cannot read within the band of the surface",
            Self::Crease => "a meeting at a spline's crease",
            Self::Reach => {
                "a crossing whose place along its edge is not the same at every point its search could not tell apart"
            }
        }
    }

    /// What this refusal is to a ladder ([`geom_core::ladder::Refusal`]), per
    /// case and exhaustive, so a case added here states its own:
    ///
    /// - a meeting within the band of a cone's apex stands as every such
    ///   reading does ([`geom_core::ladder::Refusal::of_apex`]);
    /// - a line along a cone's generator is a limit, its lead decided
    ///   zero: a pose the crossing layer does not read (row 2); so is the
    ///   within-band reader at the kernel's limit;
    /// - a meeting at a spline's crease aborts until it is split: its
    ///   producers name a floor refusal near a crease, and a meeting not
    ///   decided apart from one (in band, or decided zero), so the abort
    ///   is not the class of every case it carries, and a ladder that
    ///   reads one splits it first;
    /// - every other case did not settle on no margin and in a way the
    ///   band or a budget moves ([`geom_core::ladder::Rung::Unsettled`]).
    ///
    /// # Errors
    ///
    /// [`geom_core::ladder::Aborts`] for a meeting at a crease, not yet split.
    pub const fn refusal(self) -> Result<geom_core::ladder::Refusal, geom_core::ladder::Aborts> {
        use geom_core::ladder::{Aborts, Refusal};
        match self {
            Self::AtApex => Ok(Refusal::of_apex()),
            Self::Degenerate | Self::KernelLimit => Ok(Refusal::Limit),
            Self::Crease => Err(Aborts),
            Self::Tangency
            | Self::Meter { .. }
            | Self::Exhausted
            | Self::Spent(_)
            | Self::Floor
            | Self::Reach
            | Self::Resolvent
            | Self::Unparted
            | Self::CountDisagrees { .. } => Ok(Refusal::Unsettled),
        }
    }
}

/// Two of a root finder's own readings contradict where no legal input
/// takes them apart: a charge the finder states is exceeded, a kernel
/// fault. Only [`crate::half_angle::certified_subdivision`] raises one;
/// a count past a finder's capacity is ruled out by construction, at
/// each site, and is no fault but an `unreachable!`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RootFault {
    /// The subdivision located a count the residual cannot have: odd
    /// round a closed turn, or more than `2N` for a residual of degree
    /// `N`. A sign change on a piece read clear, the residual and its
    /// harmonics disagreeing by more than the noise the walk charges.
    ImpossibleCount,
    /// A walk that charges its jet's rounding (a root-slack meter, a
    /// touch reader) was handed a jet read with no claim about it.
    UnchargedJet,
}

impl RootFault {
    /// The two readings that contradict, in words.
    #[must_use]
    pub fn readings(self) -> &'static str {
        match self {
            Self::ImpossibleCount => {
                "a root finder located a count of roots its residual cannot have"
            }
            Self::UnchargedJet => {
                "a root finder that charges its jet's rounding was handed a jet with no claim on it"
            }
        }
    }
}

/// Why a root finder gave no decided answer.
#[derive(Debug, Clone, Copy)]
pub enum RootRefusal {
    /// A classifying sign the finder needed fell in the band's escalation
    /// gap: the caller's decision escalates.
    Escalated(Indeterminate),
    /// The residual reads in the band's gap where a root can lie: at
    /// every cut the walk can place there, over a piece the band cannot
    /// cut further, or at a located root. A reading in band of the
    /// geometry, which escalates where the carrier is the model's, and is
    /// the probe's where the caller chose the carrier (a ray or a path it
    /// can cast again).
    Touch(Indeterminate),
    /// The finder reached a limit ([`Unsettled`]).
    Unsettled(Unsettled),
    /// The finder's readings contradict ([`RootFault`]).
    Fault(RootFault),
}

impl From<Unsettled> for RootRefusal {
    fn from(why: Unsettled) -> Self {
        Self::Unsettled(why)
    }
}

/// **The refusal of a walk that cut nowhere definite**: a touch on the
/// first reading it met in the band's gap (`gap`), told as the caller's
/// `touch`, or [`Unsettled::Tangency`] where every reading it tried
/// decided zero. The one spelling of that rule for the walks
/// ([`crate::half_angle::certified_subdivision`],
/// [`crate::curve_face::composite`]).
pub fn touch_or_tangency<R: From<Unsettled>>(
    gap: Option<Indeterminate>,
    touch: impl FnOnce(Indeterminate) -> R,
) -> R {
    gap.map_or_else(|| Unsettled::Tangency.into(), touch)
}

/// **A stored root the solved-value door refused**, told as the walk's
/// refusal: a residual read definitely off is [`Unsettled::Meter`] under
/// the door's row, one in the band's escalation the caller's
/// `escalated`, an enclosure that bounded no reach [`Unsettled::Reach`],
/// and a candidate outside the enclosure its own search proved the
/// caller's `fault`, a kernel fault. The one spelling of that mapping
/// for the walks that admit their own roots
/// ([`crate::curve_face::spline_face`]).
pub fn unadmitted<R: From<Unsettled>>(
    refused: geom_core::solved::Unadmitted,
    escalated: impl FnOnce(Indeterminate) -> R,
    fault: impl FnOnce() -> R,
) -> R {
    use geom_core::solved::Unadmitted;
    match refused {
        Unadmitted::Off { row, .. } => Unsettled::Meter { row }.into(),
        Unadmitted::Unbounded { .. } => Unsettled::Reach.into(),
        Unadmitted::Undecided(diag) => escalated(diag),
        Unadmitted::Outside { .. } => fault(),
    }
}

impl From<RootFault> for RootRefusal {
    fn from(fault: RootFault) -> Self {
        Self::Fault(fault)
    }
}

impl From<Indeterminate> for RootRefusal {
    fn from(diag: Indeterminate) -> Self {
        Self::Escalated(diag)
    }
}

/// **The two ends of `[value − spread, value + spread]`, each decided
/// under `row`**: the one reading of a value known only to within
/// `spread`, each end's reading kept for a caller that names a straddle
/// of the two ([`geom_core::k_stats::straddle`]).
///
/// # Errors
///
/// The band's escalation when either end lies in its gap.
pub fn spread_readings<N: geom_core::decision::Names, T: Decide>(
    row: N,
    value: T,
    spread: T,
    band: Band,
) -> Result<(geom_core::Decided, geom_core::Decided), N::Escalation> {
    let below = geom_core::k_stats::decide_reported(row, Margin::of(value - spread), band)?;
    let above = geom_core::k_stats::decide_reported(row, Margin::of(value + spread), band)?;
    Ok((below, above))
}

/// **The two ends of a rounded value's enclosure, each decided under
/// `row`**: [`spread_readings`] of a [`geom_core::Rounded`], its ends its
/// own ([`geom_core::Rounded::lower_end`], [`geom_core::Rounded::upper_end`]).
///
/// # Errors
///
/// The band's escalation when either end lies in its gap.
pub fn rounded_readings<N: geom_core::decision::Names, T: Decide>(
    row: N,
    read: geom_core::Rounded<T>,
    band: Band,
) -> Result<(geom_core::Decided, geom_core::Decided), N::Escalation> {
    let below = geom_core::k_stats::decide_reported(row, Margin::of(read.lower_end()), band)?;
    let above = geom_core::k_stats::decide_reported(row, Margin::of(read.upper_end()), band)?;
    Ok((below, above))
}

/// The angle from an extreme of a first harmonic to its roots: geom's
/// [`geom::arc_past`], its one home.
pub use geom::arc_past;
