//! **The torus pairs' poses** ([`super`]'s module docs): a ring torus
//! against a sphere, a cylinder or another ring torus, each decided once
//! — the operands guarded, the partner's symmetry read, the critical gap
//! decided ([`super::gap`]) — and the section's components built over the
//! decided pose.
//!
//! # The symmetry reading
//!
//! A sphere is read against the torus axis by its centre's distance from
//! it (`TorusPairRead::SphereCoaxial`); a cylinder's or a torus's axis by its tilt to the
//! torus axis and its offset, the section certificate's lever and pivot
//! margins ([`axis_pose`]), and a cylinder not parallel by its tilt from
//! square ([`super::torus_arms::square_pose`]). The lever is read over
//! the torus's own ball, `|x − c| ≤ R + r`, which holds the whole torus
//! and so the whole section (the smaller of the two balls for a torus
//! pair): the value is keyed by surface pair, so no face's extent can
//! enter it, and a ball holding the section is the reach the lever needs.
//!
//! A coaxial partner is a coincidence (D10), recorded; its spine distance
//! is constant, so its gap is the closed-form tube rows, read across the
//! slack the coaxial reading admitted. A sphere off the axis has a
//! closed-form gap too, its centre's two meridian distances from the core
//! ([`SphereTorusPose`]). Every other pose's gap is the sweep, on the
//! operands as they stand, two tori's on either core ([`TorusTorusPose`]).
//! Two tori decided one surface ([`super::torus_coincidence`]) are refused
//! as a coincidence before any other question.
//!
//! # The components
//!
//! Over a transverse gap the symmetric poses count their components in
//! closed form ([`super::torus_arms`]): coaxial parallels as circles, the
//! rest classified with the general rung's carrier
//! ([`ClassCarrier::General`]), which [`super::PairSection::carry`]
//! marches over the pose's ball. A general sphere pose is the sphere
//! arm's; a general cylinder or torus pose has no closed-form count of
//! its components, so its classification is marched
//! ([`Components::Marched`]): its components are the march's, listed
//! when it is carried. Over a tangent gap the components are one tangent
//! component, a point where the pose is a touch. The one tangent gap whose
//! whole section is listed is a cylinder's and a torus's that share a
//! meridian ([`super::shared_meridian`]): the meridian and the branch that
//! crosses it. A coaxial sphere's,
//! wall's or torus's tangent parallel is listed, and its tangency stands among the
//! verdicts, only where the region (inside the Boolean the ball of the one
//! the pair's own faces can share, C3) is not decided clear of it
//! (`super::locus_listed`); the poses' rows are read over the torus's
//! ball whatever the region.

use geom::cover::Cover;
use geom::{Curve3, Surface};
use geom_core::k_stats::decide_reported;
use geom_core::work::RanOut;
use geom_core::{
    Band, Circles, Decide, Indeterminate, Margin, MarginDiag, Point2, Point3, Real, Sign, Vec2,
    Vec3,
};

use super::coaxial::Axes;
use super::gap::{Core, Gap, GapRefusal, GapRows, Spine, critical_gap};
use super::shared_meridian::SharedMeridian;
use super::torus_arms::{self, ArmRefusal, Pinch, SphereMeridian, SphereParts, SquareWall};
use super::torus_coincidence::{TorusCoincidence, TorusData, tori_coincide};
use super::{
    ClassCarrier, Coincident, ComponentShape, Components, PairPose, PairSection, PairSide,
    SectionComponent, SectionDecision, ZeroVerdict, line_tilt, square_part,
};
use crate::ExtentBall;
use crate::intersect::SectionError;
use geom_core::k_stats::decide_across_reported;

geom_core::decisions! {
    /// How a torus's partner stands to it: the axes, and a coaxial pair's
    /// tubes.
    pub enum TorusPairRead {
        /// The two axes are parallel.
        AxesTilt,
        /// The two axes are one line.
        AxesOffset,
        /// The two axes stand apart, past the swing.
        AxesOffsetFloor,
        /// The gap between the wall and the tube closes.
        CylinderGap,
        /// A cell of the wall and the tube's gap stands past the
        /// band.
        CylinderGapClear,
        /// A cell of the wall and the tube's gap is off the kinks.
        CylinderGapSmooth,
        /// A cell of the wall and the tube's gap is at the narrowest.
        CylinderGapFloor,
        /// The narrowest cell's two bounds on the wall and the tube's
        /// gap disagree.
        CylinderGapStraddle,
        /// The gap between the two tubes closes.
        ToriGap,
        /// A cell of the two tubes' gap stands past the band.
        ToriGapClear,
        /// A cell of the two tubes' gap is off the kinks.
        ToriGapSmooth,
        /// A cell of the two tubes' gap is at the narrowest.
        ToriGapFloor,
        /// The narrowest cell's two bounds on the two tubes' gap
        /// disagree.
        ToriGapStraddle,
        /// The sphere touches the tube.
        SphereGap,
        /// The sphere's centre is on the torus's axis.
        SphereCoaxial,
        /// A coaxial sphere touches the tube circle.
        SphereTube,
        /// A coaxial sphere stands off a touch, past the slack.
        SphereTubeFloor,
        /// A coaxial wall touches the tube.
        CoaxialWall,
        /// A coaxial wall stands off a touch, past the slack.
        CoaxialWallFloor,
        /// Two coaxial tubes reach each other.
        TubeReach,
        /// Two coaxial tubes' reach, past the slack.
        TubeReachFloor,
        /// Neither of two coaxial tubes holds the other.
        TubeNest,
        /// Two coaxial tubes' nesting, past the slack.
        TubeNestFloor,
        /// Which torus's ball is the smaller.
        SmallerBall,
        /// A pair touches along no curve.
        NoCurve,
        /// A ball's centre, or the foot of the torus's on a rod's axis, is on
        /// the torus's axis.
        FootOffAxis,
        /// A ball or a rod is not as a touch along a circle of the tube takes.
        NoTubeCircle,
        /// Its radius is the tube's.
        TubeRadius,
        /// That centre or foot is on the core circle.
        OnTheCore,
        /// A rod's axis lies in the core's plane.
        CorePlane,
    }
}

// ---------------------------------------------------------------------
// The axis pose
// ---------------------------------------------------------------------

/// **How a partner's axis stands to the torus axis** ([`axis_pose`]).
#[derive(Clone, Copy, Debug)]
pub enum AxisPose<T: Real> {
    /// One axis line: the coaxial reading stands at most `slack` off the
    /// partner anywhere the section can matter; `margin` the offset's
    /// `Zero` verdict.
    Coaxial {
        /// The reading's slack.
        slack: T,
        /// The offset's `Zero` margin.
        margin: MarginDiag,
    },
    /// Parallel, at offset `e` read at the pivot, with `toward` the unit
    /// direction from the torus axis to the partner's: the parallel
    /// reading stands at most `slack` off the partner anywhere the
    /// section can matter.
    Parallel {
        /// The offset.
        e: T,
        /// The unit direction from the torus axis to the partner's.
        toward: Vec3<T>,
        /// The reading's slack.
        slack: T,
    },
    /// The tilt routes the axes parallel, and the offset reads neither
    /// coaxial nor parallel across the reach.
    Undecided(Indeterminate),
    /// Tilted, or the tilt undecided.
    Other,
}

/// The lever of a tilt read about the pivot `at` over `ball`: the
/// ball's farthest distance from it, doubled (the section certificate's
/// module docs, the lever and its pivot).
pub fn lever<T: Real>(at: Point3<T>, ball: ExtentBall<T>) -> geom_core::Lever<T> {
    ball.twice_lever_from(at)
}

/// Where the turn onto the torus axis is read: the pivot, the axes' tilt
/// (the sine between them), and the partner axis's offset at the pivot.
#[derive(Clone, Copy, Debug)]
pub struct Turn<T: Real> {
    /// The pivot.
    pub at: Point3<T>,
    /// The sine between the axes.
    pub tilt: T,
    /// The partner axis's offset at the pivot.
    pub offset: T,
}

/// **Decides the axis pose** of the partner axis `(o, d)` against the
/// torus `(c, a)`, over `ball` (the section certificate's module docs,
/// the lever and its pivot, the sum). The tilt, levered from the pivot
/// `at`, only routes. Below it the partner is read as its image under the
/// turn about `at` that takes its axis onto `a`'s direction, which moves
/// it by at most the chord between the axes ([`line_tilt`]) times the
/// ball's farthest distance from `at` anywhere the section can matter:
/// the swing, plus `turn`, how far the arm's own reading moves with the
/// image where it reads a point other than the pivot (zero for a reading
/// that is the image). The offset at the pivot is decided across the
/// reach beside that swing: coaxial on the far row, parallel on the
/// floor.
pub fn axis_pose<T: Decide>(
    geom::Line { origin: c, dir: a }: geom::Line<T>,
    partner @ geom::Line { dir: d, .. }: geom::Line<T>,
    turn: impl FnOnce(&Turn<T>) -> T,
    ball: ExtentBall<T>,
    band: Band,
) -> AxisPose<T> {
    let at = ball.foot_on(partner);
    let tilt = a.get().cross(d.get()).norm();
    if !matches!(
        geom_core::k_stats::decide(
            TorusPairRead::AxesTilt,
            Margin::levered(tilt, lever(at, ball)),
            band
        ),
        Ok(Sign::Zero)
    ) {
        return AxisPose::Other;
    }
    let (perp, e) = square_part(at - c, a.get());
    let swing = line_tilt(a.get(), d.get()) * ball.lever_from(at).length()
        + turn(&Turn {
            at,
            tilt,
            offset: e,
        });
    match decide_across_reported(
        [TorusPairRead::AxesOffset, TorusPairRead::AxesOffsetFloor],
        e,
        swing,
        band,
    ) {
        Ok((Sign::Zero, margin)) => AxisPose::Coaxial {
            slack: e + swing,
            margin,
        },
        Ok((Sign::Positive, _)) => AxisPose::Parallel {
            e,
            toward: perp / e,
            slack: swing,
        },
        Ok((Sign::Negative, _)) => unreachable!(
            "the axes' offset read a distance's floor Negative: the offset is a norm, and its floor \
             is shrunk toward zero, never past it"
        ),
        Err(diag) => AxisPose::Undecided(diag.erased()),
    }
}

// ---------------------------------------------------------------------
// The refusals and the shared data
// ---------------------------------------------------------------------

/// **Which question of a torus pose was left undecided.**
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TorusQuestion {
    /// The symmetry reading: a coaxiality, a tilt or an offset, or
    /// whether two tori are one surface.
    Symmetry,
    /// The critical gap, or a coaxial pose's tube rows.
    Gap,
}

/// **Why a torus pose is not decided.**
#[derive(Clone, Debug, PartialEq)]
pub enum TorusPoseRefusal {
    /// Two tori decided one surface: a coincidence to declare, not a
    /// section.
    Coincident,
    /// A question in the band or poisoned.
    Undecided {
        /// Which question.
        question: TorusQuestion,
        /// Its diagnostics.
        diag: Indeterminate,
    },
    /// The farthest distance from the sphere's centre to the torus's core
    /// circle, the longest length the pose reads, is no size: past what
    /// the representation carries, by the torus's own size as well as by
    /// the two standing far apart. Nothing read off it is an answer.
    PastRange {
        /// The mint's refusal.
        refusal: geom_core::SizeRefusal,
    },
    /// The critical gap's sweep spent the cells it may read with one still
    /// open that it could halve: the kernel's limit, and no reading.
    Spent(RanOut),
}

impl From<TorusPoseRefusal> for SectionError {
    fn from(refusal: TorusPoseRefusal) -> Self {
        match refusal {
            TorusPoseRefusal::Coincident => Self::CoincidentSurfaces,
            TorusPoseRefusal::Undecided { diag, .. } => Self::undecided_on(diag),
            TorusPoseRefusal::PastRange { refusal } => Self::Size {
                what: "farthest distance from the sphere's centre to the torus's core circle",
                refusal,
            },
            TorusPoseRefusal::Spent(cap) => Self::Spent(cap),
        }
    }
}

/// A ring torus's data, its axis unit.
#[derive(Clone, Copy, Debug)]
pub struct Ring<T: Real> {
    /// The torus's own placement, held as it is stored.
    frame: geom::Frame<T>,
    center: Point3<T>,
    axis: geom_core::UnitVec3<T>,
    ring: geom::RingTorus<T>,
}

impl<T: Real> Ring<T> {
    /// The torus `s`, its ring as the torus holds it ([`geom::RingTorus`],
    /// decided where the torus was minted); `None` for another kind.
    pub(super) fn of(s: &Surface<T>) -> Option<Self> {
        let Surface::Torus {
            frame: carrier_frame,
            ring,
        } = *s
        else {
            return None;
        };
        // The frame's own axis, the witness it holds.
        Some(Self {
            frame: carrier_frame,
            center: carrier_frame.origin(),
            axis: carrier_frame.axis_unit(),
            ring,
        })
    }
}

impl<T: Real> Ring<T> {
    /// The torus's placement: its centre, unit axis and seam.
    #[must_use]
    pub fn frame(&self) -> geom::Frame<T> {
        // The torus's frame as it is stored: nothing re-minted.
        self.frame
    }

    /// The torus centre.
    pub fn center(&self) -> Point3<T> {
        self.center
    }

    /// The unit axis.
    pub fn axis(&self) -> Vec3<T> {
        self.axis.get()
    }

    /// `R`, the ring's major radius.
    fn big_r(self) -> T {
        self.ring.major_radius()
    }

    /// `r`, the ring's tube.
    fn r(self) -> T {
        self.ring.minor_radius()
    }

    /// `r`, as the ring holds it.
    pub(super) fn tube_size(self) -> geom_core::Size<T> {
        self.ring.minor()
    }

    /// `[R, r]`.
    pub fn radii(&self) -> [T; 2] {
        [self.big_r(), self.r()]
    }

    fn data(self) -> TorusData<T> {
        TorusData {
            center: self.center,
            axis: self.axis,
            ring: self.ring,
        }
    }

    fn core(self) -> Core<T> {
        Core::of(&self.frame(), self.ring.major())
    }

    /// The ball holding the torus, and so every section of it: its
    /// tube's ([`Cover::tube`]). A ring's radii are sizes, so only a
    /// placement that is no finite number has no tube, and its ball is
    /// poison ([`ExtentBall::of_covered`]), which a reading levered at it
    /// escalates.
    pub fn ball(self) -> ExtentBall<T> {
        ExtentBall::of_covered(Cover::tube(&self.frame(), self.big_r(), self.r()).as_ref())
    }

    /// The parallel of radius `rho` at height `z`: the torus's own frame
    /// moved up its axis, so nothing is decided or re-squared.
    fn parallel(self, rho: geom_core::Size<T>, z: T) -> Curve3<T> {
        Curve3::Circle(geom::Circle::new(
            self.frame.with_origin(self.center + self.axis.get() * z),
            rho,
        ))
    }
}

/// The cylinder × torus gap's rows.
pub(super) const CT_GAP: GapRows<crate::pair_section::torus::TorusPairRead> = crate::rows::CT_GAP;
/// The torus × torus gap's rows.
pub(super) const TT_GAP: GapRows<crate::pair_section::torus::TorusPairRead> = crate::rows::TT_GAP;

/// The sweep's verdict as the pose holds it.
pub(super) fn swept<N: geom_core::decision::Names, T: Decide>(
    ring: Ring<T>,
    spine: Spine<T>,
    radii: [T; 2],
    rows: &GapRows<N>,
    band: Band,
) -> Result<TorusGap<T>, TorusPoseRefusal> {
    match critical_gap(ring.core(), spine, radii, rows, band) {
        Ok(Gap::Transverse) => Ok(TorusGap::Transverse),
        Ok(Gap::Tangent { margin }) => Ok(TorusGap::Tangent {
            row: rows.gap().predicate(),
            margin,
            at: None,
        }),
        Err(GapRefusal::Undecided(diag)) => Err(undecided_gap(diag)),
        Err(GapRefusal::Spent(cap)) => Err(TorusPoseRefusal::Spent(cap)),
    }
}

/// **The critical gap, decided** (module docs).
#[derive(Clone, Copy, Debug)]
pub enum TorusGap<T: Real> {
    /// Every critical value stands past the band from both levels.
    Transverse,
    /// The surfaces are tangent: the row that decided it, its margin,
    /// and the one point they touch at, where a closed form reads one.
    Tangent {
        /// The deciding row.
        row: geom_core::Predicate,
        /// Its `Zero` margin.
        margin: MarginDiag,
        /// The point of touch, where the pose's closed form reads one: a
        /// sweep and a tangency along a circle give none.
        at: Option<Point3<T>>,
    },
}

impl<T: Real> TorusGap<T> {
    pub(super) fn tangency(self) -> Option<ZeroVerdict> {
        match self {
            Self::Transverse => None,
            Self::Tangent { row, margin, .. } => Some(ZeroVerdict {
                decision: SectionDecision::Tangency(row),
                margin,
            }),
        }
    }
}

/// A closed-form gap: a row decided across its slack, `Zero` a tangency
/// (at `at`, where one point reads it, else along a parallel).
fn closed_gap<N: geom_core::decision::Names, T: Real>(
    row: N,
    (sign, margin): (Sign, MarginDiag),
    at: Option<Point3<T>>,
) -> TorusGap<T> {
    match sign {
        Sign::Zero => TorusGap::Tangent {
            row: row.predicate(),
            margin,
            at,
        },
        Sign::Positive | Sign::Negative => TorusGap::Transverse,
    }
}

fn undecided_gap(diag: Indeterminate) -> TorusPoseRefusal {
    TorusPoseRefusal::Undecided {
        question: TorusQuestion::Gap,
        diag,
    }
}

fn undecided_symmetry(diag: Indeterminate) -> TorusPoseRefusal {
    TorusPoseRefusal::Undecided {
        question: TorusQuestion::Symmetry,
        diag,
    }
}

impl SectionError {
    /// **Whether this is a crossing's side of a line left undecided**, and
    /// the side's reading: [`Self::Unordered`]'s question with its margin in
    /// the band's gap, which stands as an escalation ([`Self::refusal`]).
    /// The carriers cross there all the same, so it is no tangency.
    #[must_use]
    pub fn crossing_side_undecided(&self) -> Option<geom_core::Predicate> {
        use super::RulingRead as R;
        use super::torus_arms::TorusArmRead as A;
        let Self::Escalated(diag) = self else {
            return None;
        };
        let crossing = matches!(
            diag.decided::<A>(),
            Some(A::SquareFoldHalf | A::SquareEdgeOver)
        ) || matches!(diag.decided::<R>(), Some(R::CrossingTurn | R::CrossingSide));
        crossing.then_some(diag.predicate)
    }
}

/// An arm's refusal as the value's.
fn arm_refused(refusal: ArmRefusal) -> SectionError {
    match refusal {
        ArmRefusal::Pinch(p) => pinched(p),
        // An undecided side is the value's escalation, as a pinch's is
        // ([`pinched`]); a side decided `Zero` is the crossing unordered.
        ArmRefusal::Unordered {
            undecided: Some(diag),
            ..
        } => SectionError::undecided_on(diag),
        ArmRefusal::Unordered {
            predicate,
            undecided: None,
        } => SectionError::Unordered { predicate },
    }
}

fn pinched(p: Pinch) -> SectionError {
    match p.undecided {
        Some(diag) => SectionError::undecided_on(diag),
        None => SectionError::Pinched { predicate: p.name },
    }
}

/// Two parallels through the crossings of the tube circle `(R, 0)` of
/// radius `r` with the circle `(x2, z2)` of radius `r2` in the meridian
/// half-plane. Each crossing lies on the tube circle, so its distance
/// from the axis is at least `R − r` in real numbers; no row decides it
/// at the crossing, and its mint refuses typed ([`SectionError::Size`]).
fn crossing_parallels<T: Real>(
    ring: Ring<T>,
    (x2, z2, r2): (T, T, T),
    winds: [bool; 2],
) -> Result<Vec<SectionComponent<T>>, SectionError> {
    let (c1, c2) = (Point2::new(ring.big_r(), T::zero()), Point2::new(x2, z2));
    let toward = c2 - c1;
    Circles::new(toward.norm(), ring.r(), r2)
        .at(c1, c2)
        .crossings()
        .into_iter()
        .map(|p| {
            let rho = crate::intersect::section_size(p.x, "crossing parallel's radius")?;
            Ok(SectionComponent::closed_form(
                ComponentShape::Loop,
                winds,
                None,
                ClassCarrier::Closed(ring.parallel(rho, p.y)),
            ))
        })
        .collect()
}

/// The one component a tangent pose lists: a point where the arm reads a
/// touch there, else a tangent loop.
pub(super) fn tangent_component<T: Real>(
    touch: Option<Point3<T>>,
    winds: [bool; 2],
) -> SectionComponent<T> {
    let (shape, winds) = if touch.is_some() {
        (ComponentShape::Point, [false, false])
    } else {
        (ComponentShape::Loop, winds)
    };
    SectionComponent::closed_form(
        shape,
        winds,
        touch,
        ClassCarrier::Unminted(super::NoCarrier::Tangent),
    )
}

/// The tangent loop of a coaxial pose the arm reads `Zero`, carrying the
/// parallel the pose certifies ([`ClassCarrier::Tangent`]), where it is
/// listed, beside whether it is: none where `region` is decided clear of
/// the parallel ([`super::listed_locus`]), which takes its tangency with
/// it ([`super::where_reached`]).
fn tangent_parallel_component<T: Decide>(
    parallel: Option<Curve3<T>>,
    winds: [bool; 2],
    region: Option<ExtentBall<T>>,
    band: Band,
) -> (Vec<SectionComponent<T>>, bool) {
    let parallel = parallel.unwrap_or_else(|| {
        unreachable!("a coaxial pose whose tube or wall row reads Zero names its tangent parallel")
    });
    let ball = super::cylinders::closed_form_ball(&parallel);
    super::listed_locus(region, ball, band, || {
        SectionComponent::closed_form(
            ComponentShape::Loop,
            winds,
            None,
            ClassCarrier::Tangent(parallel),
        )
    })
}

/// An arm's loops, listed in (torus, partner) order, in the order asked.
fn in_order<T: Real>(
    mut loops: Vec<SectionComponent<T>>,
    torus_first: bool,
) -> Vec<SectionComponent<T>> {
    for c in &mut loops {
        c.winds = order(torus_first, c.winds);
    }
    loops
}

/// `[on_torus, on_partner]` in the order asked.
fn order(torus_first: bool, [torus, partner]: [bool; 2]) -> [bool; 2] {
    if torus_first {
        [torus, partner]
    } else {
        [partner, torus]
    }
}

// ---------------------------------------------------------------------
// Sphere × torus
// ---------------------------------------------------------------------

/// **How the sphere stands to the torus**, decided.
#[derive(Clone, Copy, Debug)]
pub enum StStance {
    /// The sphere's centre on the torus axis (`TorusPairRead::SphereCoaxial` decided
    /// `Zero`): two parallels, a tangent one, or nothing, by the tube row.
    Coaxial {
        /// The coaxiality's margin: a coincidence its consumer records.
        coaxial: MarginDiag,
        /// `TorusPairRead::SphereTube`: the sphere cuts the tube circle.
        tube: (Sign, MarginDiag),
    },
    /// The centre definitely off the axis.
    Apart,
}

/// **The sphere × torus pose, decided once**: the sphere's radius
/// guarded (the torus holds its ring), the sphere's centre read against the
/// torus axis, and the critical gap decided (module docs).
#[derive(Clone, Debug)]
pub struct SphereTorusPose<T: Real> {
    sphere: Surface<T>,
    torus: Surface<T>,
    sphere_first: bool,
    ring: Ring<T>,
    center: Point3<T>,
    radius: T,
    stance: StStance,
    gap: TorusGap<T>,
}

impl<T: Decide> SphereTorusPose<T> {
    /// **Decides the pose of `a` and `b`**, a sphere and a torus in either
    /// order. In order:
    /// `TorusPairRead::SphereCoaxial`, the centre's distance from the torus axis; then the
    /// coaxial tube row (`TorusPairRead::SphereTube`) or the closed-form critical
    /// gap (`TorusPairRead::SphereGap`), each on lengths read as sizes.
    ///
    /// # Errors
    ///
    /// [`TorusPoseRefusal`]; a pair that is not a sphere and a torus is
    /// `None`.
    pub fn decide(
        a: &Surface<T>,
        b: &Surface<T>,
        band: Band,
    ) -> Option<Result<Self, TorusPoseRefusal>> {
        let (sphere, torus, sphere_first) = match (a, b) {
            (Surface::Sphere { .. }, Surface::Torus { .. }) => (a, b, true),
            (Surface::Torus { .. }, Surface::Sphere { .. }) => (b, a, false),
            _ => return None,
        };
        let &Surface::Sphere { frame, radius, .. } = sphere else {
            return None;
        };
        let center = frame.origin();
        let ring = Ring::of(torus)?;
        Some((|| {
            let (perp, s, h) = off_the_core(center, ring.center, ring.axis.get());
            let coaxial = decide_reported(TorusPairRead::SphereCoaxial, Margin::of(s), band)
                .map_err(|e| undecided_symmetry(e.erased()))?;
            // The farthest core point's distance, the longest length the
            // tube and gap rows read: past the range, their margins are
            // definite of no length.
            geom_core::Size::new(Vec2::new(s + ring.big_r(), h).norm())
                .map_err(|refusal| TorusPoseRefusal::PastRange { refusal })?;
            let (stance, gap) = if coaxial.sign == Sign::Zero {
                // The centre's distance from every core point as the
                // coaxial reading has it, and the sphere against the tube
                // circle there, read across the offset `s` the reading
                // dropped: each core point's true distance is within `s`
                // of it.
                let cut = coaxial_tube_cut(ring.big_r(), ring.r(), radius.get(), h);
                let tube = decide_across_reported(
                    [TorusPairRead::SphereTube, TorusPairRead::SphereTubeFloor],
                    cut,
                    s,
                    band,
                )
                .map_err(|e| undecided_gap(e.erased()))?;
                (
                    StStance::Coaxial {
                        coaxial: coaxial.margin,
                        tube,
                    },
                    closed_gap(TorusPairRead::SphereTube, tube, None),
                )
            } else {
                (
                    StStance::Apart,
                    sphere_gap(ring, (perp, s, h), radius.get(), band)?,
                )
            };
            Ok(Self {
                sphere: sphere.clone(),
                torus: torus.clone(),
                sphere_first,
                ring,
                center,
                radius: radius.get(),
                stance,
                gap,
            })
        })())
    }

    /// The two surfaces in the order the pose was asked of.
    pub fn operands(&self) -> (&Surface<T>, &Surface<T>) {
        if self.sphere_first {
            (&self.sphere, &self.torus)
        } else {
            (&self.torus, &self.sphere)
        }
    }

    /// The sphere, as given.
    pub fn sphere(&self) -> &Surface<T> {
        &self.sphere
    }

    /// The torus, as given.
    pub fn torus(&self) -> &Surface<T> {
        &self.torus
    }

    /// The torus, guarded.
    pub fn ring(&self) -> Ring<T> {
        self.ring
    }

    /// The sphere's own ball, which holds the section.
    pub fn ball(&self) -> ExtentBall<T> {
        ExtentBall::of_covered(self.sphere.cover().as_ref().ok())
    }

    /// How the sphere stands.
    pub fn stance(&self) -> StStance {
        self.stance
    }

    /// The critical gap.
    pub fn gap(&self) -> TorusGap<T> {
        self.gap
    }

    /// **The tangency the pose decided**, if any: classification data at
    /// every reader, never a carrier.
    pub fn tangency(&self) -> Option<ZeroVerdict> {
        self.gap.tangency()
    }
}

impl<T: Decide> SphereTorusPose<T> {
    /// **The parallel the coaxial tangency touches along**, where the pose
    /// is coaxial and its tube row decided `Zero`: the contact point of
    /// the tube circle and the sphere's meridian in their half-plane
    /// ([`geom_core::CirclesAt::contact`], external and internal alike),
    /// swept about the axis. `None` for every other pose.
    ///
    /// # Errors
    ///
    /// [`SectionError::Size`] where the contact's distance from the axis
    /// is no size: it lies on the tube circle, at least `R − r` off the
    /// axis in real numbers, which no row decides at the contact.
    pub(crate) fn tangent_parallel(&self) -> Result<Option<Curve3<T>>, SectionError> {
        let StStance::Coaxial { tube, .. } = self.stance else {
            return Ok(None);
        };
        if tube.0 != Sign::Zero {
            return Ok(None);
        }
        let ring = self.ring;
        let ca = (self.center - ring.center).dot(ring.axis.get());
        let (c1, c2) = (
            Point2::new(ring.big_r(), T::zero()),
            Point2::new(T::zero(), ca),
        );
        let p = Circles::new((c2 - c1).norm(), ring.r(), self.radius)
            .at(c1, c2)
            .contact();
        let rho = crate::intersect::section_size(p.x, "tangent parallel's radius")?;
        Ok(Some(ring.parallel(rho, p.y)))
    }

    /// The margins that decided [`Self::tangent_parallel`]: the
    /// coaxiality's and the tube row's Zero, jointly.
    pub(crate) fn tangent_margin(&self) -> Option<MarginDiag> {
        match self.stance {
            StStance::Coaxial { coaxial, tube } if tube.0 == Sign::Zero => {
                Some(coaxial.jointly(tube.1))
            }
            _ => None,
        }
    }
}

/// **The sphere × torus gap in closed form**: the sphere's centre stands
/// `ρ = s` from the torus axis and `h` along it, so the core circle's
/// critical distances from it are the two meridian ones, `√((ρ ∓ R)² +
/// h²)`, to the core points in its half-plane and opposite (the sweep's
/// one-variable `D` has its critical points there and nowhere else). The
/// gap is the least of their distances from the levels `r + r_s` and
/// `|r − r_s|`. A `Zero` is read at the core point whose distance it was.
fn sphere_gap<T: Decide>(
    ring: Ring<T>,
    (perp, rho, h): (Vec3<T>, T, T),
    radius: T,
    band: Band,
) -> Result<TorusGap<T>, TorusPoseRefusal> {
    let (near, far) = critical_gaps(ring.big_r(), ring.r(), radius, (rho, h));
    let gap = near.min(far);
    let read = decide_reported(TorusPairRead::SphereGap, Margin::of(gap), band)
        .map_err(|e| undecided_gap(e.erased()))?;
    let side = (near - far).select_le_zero(T::one(), T::zero() - T::one());
    let at = ring.center + perp / rho * (ring.big_r() * side);
    Ok(closed_gap(
        TorusPairRead::SphereGap,
        (read.sign, read.margin),
        Some(at),
    ))
}

/// **A point against a torus's core** (`TorusPairRead::SphereCoaxial`, and the chains of
/// `TorusPairRead::SphereGap` and `ConeTorusRead::ApexOnTorus`): `q` the point less the
/// torus's centre, its part square to the axis and that part's length
/// `ρ` ([`square_part`]), and its height `h` on the axis, as
/// `(square part, ρ, h)`. The admission floor's family rows read it at
/// `f64` and at `Interval`.
pub(crate) fn off_the_core<T: Real>(
    point: Point3<T>,
    center: Point3<T>,
    axis: Vec3<T>,
) -> (Vec3<T>, T, T) {
    let q = point - center;
    let (perp, rho) = square_part(q, axis);
    (perp, rho, q.dot(axis))
}

/// **The sphere × torus gap's two meridian readings** ([`sphere_gap`]):
/// the core points' distances `√((ρ ∓ R)² + h²)` from a centre `ρ` off
/// the axis and `h` along it, each read as its least stand from the
/// levels `r + r_s` and `|r − r_s|`, as `(near, far)`.
pub(crate) fn critical_gaps<T: Real>(big_r: T, r: T, radius: T, (rho, h): (T, T)) -> (T, T) {
    let levels = [r + radius, (r - radius).abs()];
    let of = |d: T| (d - levels[0]).abs().min((d - levels[1]).abs());
    (
        of(Vec2::new(rho - big_r, h).norm()),
        of(Vec2::new(rho + big_r, h).norm()),
    )
}

/// **A coaxial sphere against the tube circle** (`TorusPairRead::SphereTube`): the
/// core's distance `d = ‖(R, h)‖` from a centre `h` along the axis, and
/// `min(d + r − R_s, R_s − |d − r|)`.
pub(crate) fn coaxial_tube_cut<T: Real>(big_r: T, r: T, radius: T, h: T) -> T {
    let d = Vec2::new(big_r, h).norm();
    (d + r - radius).min(radius - (d - r).abs())
}

/// The sphere × torus section over its decided pose: a coaxial pose's
/// tangent parallel is listed, and its tangency stands among the
/// verdicts, only where `region` is not decided clear of it
/// ([`tangent_parallel_component`]).
pub(super) fn sphere_torus<T: Decide>(
    pose: SphereTorusPose<T>,
    region: Option<ExtentBall<T>>,
    band: Band,
) -> Result<PairSection<T>, SectionError> {
    let ring = pose.ring;
    let torus_first = !pose.sphere_first;
    let mut decided = Vec::new();
    // Each arm answers its loops beside whether its tangent parallel,
    // where the pose stands on one, is listed.
    let (components, listed) = match pose.stance {
        StStance::Coaxial { coaxial, tube } => {
            decided.push(ZeroVerdict {
                decision: SectionDecision::Coincidence(Coincident::SphereTorus),
                margin: coaxial,
            });
            let winds = order(torus_first, [true, false]);
            match tube.0 {
                Sign::Positive => {
                    let ca = (pose.center - ring.center).dot(ring.axis.get());
                    (
                        crossing_parallels(ring, (T::zero(), ca, pose.radius), winds)?,
                        true,
                    )
                }
                Sign::Zero => {
                    tangent_parallel_component(pose.tangent_parallel()?, winds, region, band)
                }
                Sign::Negative => (Vec::new(), true),
            }
        }
        StStance::Apart => {
            let meridian =
                SphereMeridian::of(ring.center, ring.axis.get(), ring.big_r(), pose.center);
            let radii = ring.radii();
            match pose.gap {
                TorusGap::Transverse => {
                    let essential = || {
                        let c = SectionComponent::closed_form(
                            ComponentShape::Loop,
                            order(torus_first, [true, false]),
                            None,
                            ClassCarrier::General,
                        );
                        vec![c.clone(), c]
                    };
                    let loops = match torus_arms::sphere_arm(radii, &meridian, pose.radius, band)
                        .map_err(pinched)?
                    {
                        SphereParts::AroundAxis | SphereParts::AroundTube => essential(),
                        SphereParts::Parts(parts) => in_order(parts, torus_first),
                    };
                    (loops, true)
                }
                TorusGap::Tangent { .. } => {
                    let touch = match torus_arms::sphere_arm(radii, &meridian, pose.radius, band) {
                        Err(tan) if tan.undecided.is_none() => {
                            torus_arms::sphere_touch(tan, radii, &meridian, pose.radius, band)
                        }
                        _ => None,
                    };
                    (
                        vec![tangent_component(touch, order(torus_first, [false, false]))],
                        true,
                    )
                }
            }
        }
    };
    decided.extend(super::where_reached(pose.tangency(), listed));
    Ok(PairSection {
        lever: crate::uniform_curvature_arm(&pose.torus),
        pose: PairPose::SphereTorus(pose),
        decided,
        components: Components::Counted(components),
        nodes: Vec::new(),
        node_sets: Vec::new(),
        joints: Vec::new(),
    })
}

// ---------------------------------------------------------------------
// Cylinder × torus
// ---------------------------------------------------------------------

/// **How the cylinder stands to the torus**, decided.
#[derive(Clone, Copy, Debug)]
pub enum CtStance<T: Real> {
    /// Coaxial: two parallels, a tangent one, or nothing, by the wall row
    /// (`TorusPairRead::CoaxialWall`).
    Coaxial {
        /// The coaxiality's margin: a coincidence its consumer records.
        coaxial: MarginDiag,
        /// The wall row.
        wall: (Sign, MarginDiag),
    },
    /// Parallel axes ([`AxisPose::Parallel`]).
    Parallel {
        /// The offset at the pivot.
        e: T,
        /// The unit direction from the torus axis to the wall's.
        toward: Vec3<T>,
        /// The reading's slack.
        slack: T,
    },
    /// The wall's axis square to the torus axis.
    Square(SquareWall<T>),
    /// Every other pose.
    General,
}

/// The one tangency whose whole section is read in closed form
/// ([`super::shared_meridian`]): the axis on the core circle, the radii
/// one. The gap has decided the pair tangent already, so the class
/// undecided is that tangency still, with no more of its section told:
/// one unminted component, which nothing cuts along.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the class, then the tangency that the gap decided where the class is undecided: nothing read under an undecided class is kept"
)]
fn listed_meridian<T: Decide>(
    ring: Ring<T>,
    wall: &SquareWall<T>,
    radius: T,
    band: Band,
) -> Option<SharedMeridian<T>> {
    let class = geom_core::k_stats::sealed(|| SharedMeridian::read(ring, wall, radius, band));
    if class.look().is_ok() {
        return class.splice().ok().flatten();
    }
    let _undecided = class.superseded();
    None
}

/// **The cylinder × torus pose, decided once** (module docs).
#[derive(Clone, Debug)]
pub struct CylinderTorusPose<T: Real> {
    cylinder: Surface<T>,
    torus: Surface<T>,
    cylinder_first: bool,
    ring: Ring<T>,
    radius: T,
    radius_size: geom_core::Size<T>,
    stance: CtStance<T>,
    gap: TorusGap<T>,
    meridian: Option<SharedMeridian<T>>,
}

impl<T: Decide> CylinderTorusPose<T> {
    /// **Decides the pose of `a` and `b`**, a cylinder and a torus in
    /// either order: the
    /// axis pose over the torus's ball, then square; then the coaxial wall
    /// row or the critical gap's sweep.
    ///
    /// # Errors
    ///
    /// [`TorusPoseRefusal`]; another pair is `None`.
    pub fn decide(
        a: &Surface<T>,
        b: &Surface<T>,
        band: Band,
    ) -> Option<Result<Self, TorusPoseRefusal>> {
        let (cylinder, torus, cylinder_first) = match (a, b) {
            (Surface::Cylinder { .. }, Surface::Torus { .. }) => (a, b, true),
            (Surface::Torus { .. }, Surface::Cylinder { .. }) => (b, a, false),
            _ => return None,
        };
        let &Surface::Cylinder { radius, .. } = cylinder else {
            return None;
        };
        let cylinder_axis = cylinder.axis_line()?;
        let ring = Ring::of(torus)?;
        Some((|| {
            let ring_axis = ring.frame().axis_line();
            let line = Spine::Line(cylinder_axis);
            let sweep = || swept(ring, line, [ring.r(), radius.get()], &CT_GAP, band);
            let (stance, gap) =
                match axis_pose(ring_axis, cylinder_axis, |_| T::zero(), ring.ball(), band) {
                    AxisPose::Coaxial { slack, margin } => {
                        let wall = decide_across_reported(
                            [TorusPairRead::CoaxialWall, TorusPairRead::CoaxialWallFloor],
                            ring.r() - (radius.get() - ring.big_r()).abs(),
                            slack,
                            band,
                        )
                        .map_err(|e| undecided_gap(e.erased()))?;
                        (
                            CtStance::Coaxial {
                                coaxial: margin,
                                wall,
                            },
                            closed_gap(TorusPairRead::CoaxialWall, wall, None),
                        )
                    }
                    AxisPose::Parallel { e, toward, slack } => {
                        (CtStance::Parallel { e, toward, slack }, sweep()?)
                    }
                    AxisPose::Undecided(diag) => return Err(undecided_symmetry(diag)),
                    AxisPose::Other => match torus_arms::square_pose(ring, cylinder_axis, band) {
                        Some(wall) => (CtStance::Square(wall), sweep()?),
                        None => (CtStance::General, sweep()?),
                    },
                };
            let meridian = match (&stance, gap) {
                (CtStance::Square(wall), TorusGap::Tangent { .. }) => {
                    listed_meridian(ring, wall, radius.get(), band)
                }
                _ => None,
            };
            Ok(Self {
                meridian,
                cylinder: cylinder.clone(),
                torus: torus.clone(),
                cylinder_first,
                ring,
                radius: radius.get(),
                radius_size: radius.size(),
                stance,
                gap,
            })
        })())
    }

    /// The two surfaces in the order the pose was asked of.
    pub fn operands(&self) -> (&Surface<T>, &Surface<T>) {
        if self.cylinder_first {
            (&self.cylinder, &self.torus)
        } else {
            (&self.torus, &self.cylinder)
        }
    }

    /// The cylinder, as given.
    pub fn cylinder(&self) -> &Surface<T> {
        &self.cylinder
    }

    /// The torus, as given.
    pub fn torus(&self) -> &Surface<T> {
        &self.torus
    }

    /// The torus, guarded.
    pub fn ring(&self) -> Ring<T> {
        self.ring
    }

    /// The torus's ball, which holds the section.
    pub fn ball(&self) -> ExtentBall<T> {
        self.ring.ball()
    }

    /// The cylinder's radius.
    pub fn radius(&self) -> T {
        self.radius
    }

    /// How the cylinder stands.
    pub fn stance(&self) -> CtStance<T> {
        self.stance
    }

    /// The critical gap.
    pub fn gap(&self) -> TorusGap<T> {
        self.gap
    }

    /// The tangency the pose decided, if any.
    pub fn tangency(&self) -> Option<ZeroVerdict> {
        self.gap.tangency()
    }

    /// The meridian the two surfaces share, where the pose decided one
    /// ([`super::shared_meridian`]).
    pub fn shared_meridian(&self) -> Option<&SharedMeridian<T>> {
        self.meridian.as_ref()
    }
}

impl<T: Decide> CylinderTorusPose<T> {
    /// **The parallel the coaxial tangency touches along**, where the pose
    /// is coaxial and its wall row decided `Zero`: the cylinder's own
    /// radius in the torus's equator plane, where the wall touches the
    /// tube's inner or outer equator. `None` for every other pose.
    pub(crate) fn tangent_parallel(&self) -> Option<Curve3<T>> {
        match self.stance {
            CtStance::Coaxial { wall, .. } if wall.0 == Sign::Zero => {
                Some(self.ring.parallel(self.radius_size, T::zero()))
            }
            _ => None,
        }
    }

    /// The margins that decided [`Self::tangent_parallel`]: the
    /// coaxiality's and the wall row's Zero, jointly.
    pub(crate) fn tangent_margin(&self) -> Option<MarginDiag> {
        match self.stance {
            CtStance::Coaxial { coaxial, wall } if wall.0 == Sign::Zero => {
                Some(coaxial.jointly(wall.1))
            }
            _ => None,
        }
    }
}

/// **Whether a ball or a rod is shown to touch a torus along no curve** by
/// its radius and its place, with no reading of their gap. Not shown says
/// nothing, and leaves nothing on the record; `false` for any other pair.
///
/// Along a curve of tangency an offset of one length, `|r_s − r|` or
/// `r_s + r`, stands square to the core circle and to the ball's centre or the
/// rod's axis. If its foot on the core moves, an arc of the circle, and so all
/// of it, stands at one distance from the centre or the axis, and the pair is
/// coaxial. So off a common axis the foot is one point and the curve is the
/// tube's circle about it: the radius is the tube's, the centre is on the core,
/// and a rod runs along the core's tangent there. Any of these that fails shows
/// it, once the centre, or the rod's point nearest the torus's centre, is
/// decided off the torus's axis. A rod's tilt alone shows nothing before that,
/// since a coaxial rod touches along a parallel.
pub fn shown_off_every_tube_circle<T: Decide>(a: &Surface<T>, b: &Surface<T>, band: Band) -> bool {
    let (partner, ring) = match (Ring::of(a), Ring::of(b)) {
        (None, Some(ring)) => (a, ring),
        (Some(ring), None) => (b, ring),
        _ => return false,
    };
    let axis = ring.axis.get();
    let from = |at| lever(at, ring.ball());
    let (radius, at, lean) = match *partner {
        Surface::Sphere { frame, radius } => (radius.get(), frame.origin(), None),
        Surface::Cylinder { radius, .. } => {
            let Some(line) = partner.axis_line() else {
                return false;
            };
            let at = line.foot(ring.center);
            let lean = Margin::levered(axis.dot(line.dir.get()), from(at));
            (radius.get(), at, Some(lean))
        }
        _ => return false,
    };
    let (_, rho, h) = off_the_core(at, ring.center, axis);
    let nonzero = |question, margin| {
        geom_core::k_stats::decide(question, margin, band)
            .map(|sign| sign != Sign::Zero)
            .map_err(geom_core::Escalation::erased)
    };
    let from_core = Vec2::new(rho - ring.big_r(), h).norm();
    let conditions = [
        Some((TorusPairRead::TubeRadius, Margin::of(radius - ring.r()))),
        Some((TorusPairRead::OnTheCore, Margin::of(from_core))),
        lean.map(|lean| (TorusPairRead::CorePlane, lean)),
    ];
    let read = || {
        Ok::<_, Indeterminate>(
            nonzero(TorusPairRead::FootOffAxis, Margin::of(rho))?
                // any-climb: pin — a_condition_that_fails_answers_past_one_in_band
                && geom_core::ladder::climb_any(
                    TorusPairRead::NoTubeCircle,
                    conditions.into_iter().flatten(),
                    |(question, margin)| nonzero(question, margin),
                    |cause| Ok(geom_core::ladder::Refusal::Margin(*cause)),
                )?,
        )
    };
    let shown = |read: &Result<bool, Indeterminate>| matches!(read, Ok(true));
    let read = geom_core::k_stats::step(
        "not shown is no answer: the pair's gap is read next, and the answer rests on that",
        || geom_core::k_stats::asked_bare(TorusPairRead::NoCurve, read),
        |read| !shown(read),
    );
    shown(&read)
}

/// **Whether a torus and another torus or a cone are shown to touch along no
/// curve** by the pair's critical gap ([`TorusGap::Transverse`]): `false` where
/// the gap closes, which does not say along what they touch, and of any other
/// pair.
///
/// A tangency is a critical point of the distance between the cores at one of
/// its two levels, the sum of the tubes and their difference, and a clear gap has
/// every critical value past the band from both. So the two carriers are tangent
/// at no point, at every member of a box that decides it and however their axes
/// stand. They may still cross, or be linked.
///
/// A cone's apex on the torus answers `false`: the two may meet there at a
/// point, but the gap, which says so of every other point, is not read
/// ([`super::KtStance::Apex`]). So does a pair on one axis, whose parallels are
/// [`super::coaxial_tangent`]'s.
///
/// # Errors
///
/// The gap is undecided, or its sweep spent the cells it may read.
pub fn tangent_nowhere<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    band: Band,
) -> Result<bool, SectionError> {
    let clear = |gap| matches!(gap, TorusGap::Transverse);
    geom_core::k_stats::asked_bare(TorusPairRead::NoCurve, || {
        if let Some(pose) = TorusTorusPose::decide(a, b, band) {
            return Ok(clear(pose?.gap()));
        }
        match super::ConeTorusPose::decide(a, b, band) {
            Some(pose) => Ok(match pose?.stance() {
                super::KtStance::Apart(gap) => clear(gap),
                super::KtStance::Coaxial { .. } | super::KtStance::Apex(_) => false,
            }),
            None => Ok(false),
        }
    })
}

/// The cylinder × torus section over its decided pose: a coaxial pose's
/// tangent parallel is listed, and its tangency stands among the
/// verdicts, only where `region` is not decided clear of it
/// ([`tangent_parallel_component`]).
pub(super) fn cylinder_torus<T: Decide>(
    pose: CylinderTorusPose<T>,
    region: Option<ExtentBall<T>>,
    band: Band,
) -> Result<PairSection<T>, SectionError> {
    let ring = pose.ring;
    let torus_first = !pose.cylinder_first;
    let (axis, radii, rc) = (ring.frame().axis_line(), ring.radii(), pose.radius);
    let mut decided = Vec::new();
    // A touch's loop with no carrier: listed whatever the region.
    let tangent = |touch| {
        (
            Components::Counted(vec![tangent_component(
                touch,
                order(torus_first, [false, false]),
            )]),
            true,
        )
    };
    let (mut nodes, mut node_sets) = (Vec::new(), Vec::new());
    // Each arm answers its loops beside whether its tangent parallel,
    // where the pose stands on one, is listed.
    let (components, listed) = match (pose.stance, pose.gap) {
        (CtStance::Coaxial { coaxial, wall }, _) => {
            decided.push(ZeroVerdict {
                decision: SectionDecision::Coincidence(Coincident::CylinderTorus),
                margin: coaxial,
            });
            let winds = order(torus_first, [true, true]);
            match wall.0 {
                Sign::Positive => {
                    let dr = rc - ring.big_r();
                    let t = ((ring.r() - dr.abs()) * (ring.r() + dr.abs())).sqrt();
                    let parallels = [t, T::zero() - t]
                        .into_iter()
                        .map(|z| {
                            SectionComponent::closed_form(
                                ComponentShape::Loop,
                                winds,
                                None,
                                ClassCarrier::Closed(ring.parallel(pose.radius_size, z)),
                            )
                        })
                        .collect();
                    (Components::Counted(parallels), true)
                }
                Sign::Zero => {
                    let (listing, listed) =
                        tangent_parallel_component(pose.tangent_parallel(), winds, region, band);
                    (Components::Counted(listing), listed)
                }
                Sign::Negative => (Components::Counted(Vec::new()), true),
            }
        }
        (CtStance::Parallel { e, toward, slack }, TorusGap::Transverse) => {
            let parts =
                torus_arms::parallel_cylinder_arm(axis, radii, (e, slack), toward, rc, band)
                    .map_err(pinched)?;
            (Components::Counted(in_order(parts, torus_first)), true)
        }
        (CtStance::Parallel { e, toward, slack }, TorusGap::Tangent { .. }) => {
            let touch = match torus_arms::parallel_cylinder_arm(
                axis,
                radii,
                (e, slack),
                toward,
                rc,
                band,
            ) {
                Err(tan) => pose.cylinder.axis_line().and_then(|wall| {
                    torus_arms::parallel_cylinder_touch(
                        tan,
                        (axis, radii),
                        (e, slack),
                        (wall, rc),
                        band,
                    )
                }),
                Ok(_) => None,
            };
            tangent(touch)
        }
        (CtStance::Square(wall), TorusGap::Transverse) => {
            let parts = torus_arms::square_cylinder_arm(axis, radii, &wall, rc, band)
                .map_err(arm_refused)?;
            (Components::Counted(in_order(parts, torus_first)), true)
        }
        (CtStance::Square(_), TorusGap::Tangent { .. })
            if let Some(meridian) = pose.shared_meridian() =>
        {
            decided.push(ZeroVerdict {
                decision: SectionDecision::Coincidence(Coincident::SharedMeridian),
                margin: meridian.margin(),
            });
            let arcs = meridian.arcs();
            nodes = meridian
                .nodes(if torus_first {
                    PairSide::First
                } else {
                    PairSide::Second
                })
                .to_vec();
            node_sets = super::node_joined(&arcs, nodes.len(), [true, true]);
            (Components::Counted(arcs), true)
        }
        (CtStance::Square(_) | CtStance::General, TorusGap::Tangent { .. }) => tangent(None),
        (CtStance::General, TorusGap::Transverse) => (Components::Marched, true),
    };
    decided.extend(super::where_reached(pose.tangency(), listed));
    Ok(PairSection {
        lever: crate::uniform_curvature_arm(&pose.torus),
        pose: PairPose::CylinderTorus(pose),
        decided,
        components,
        nodes,
        node_sets,
        joints: Vec::new(),
    })
}

// ---------------------------------------------------------------------
// Torus × torus
// ---------------------------------------------------------------------

/// **How the second torus stands to the first**, decided.
#[derive(Clone, Copy, Debug)]
pub enum TtStance<T: Real> {
    /// Coaxial and not coincident: two parallels, a tangent one, or
    /// nothing, by the tube rows.
    Coaxial {
        /// The coaxiality's margin: a coincidence its consumer records.
        coaxial: MarginDiag,
        /// The tube rows, the first `Zero` or both definite.
        tube: (Sign, MarginDiag),
    },
    /// Parallel axes ([`AxisPose::Parallel`]).
    Parallel {
        /// The offset at the pivot.
        e: T,
        /// The unit direction from the first axis to the second.
        toward: Vec3<T>,
        /// The reading's slack.
        slack: T,
    },
    /// Every other pose.
    General,
}

/// **The torus × torus pose, decided once** (module docs).
#[derive(Clone, Debug)]
pub struct TorusTorusPose<T: Real> {
    first: Surface<T>,
    second: Surface<T>,
    rings: [Ring<T>; 2],
    ball: ExtentBall<T>,
    stance: TtStance<T>,
    gap: TorusGap<T>,
}

/// Two distinct tori read up to their axes: the rings, the ball the
/// axes were read over, and the axis pose of the second.
struct ToriAxes<T: Real> {
    rings: [Ring<T>; 2],
    ball: ExtentBall<T>,
    axes: AxisPose<T>,
}

impl<T: Decide> ToriAxes<T> {
    /// Whether the two are one surface ([`tori_coincide`]), then the axis
    /// pose of the torus with the smaller ball against the other, over that
    /// ball: the same reading in either order, the rings and the parallel
    /// pose's direction in the order asked. `None` where either is no torus.
    fn read(a: &Surface<T>, b: &Surface<T>, band: Band) -> Option<Result<Self, TorusPoseRefusal>> {
        let (r1, r2) = (Ring::of(a)?, Ring::of(b)?);
        Some((|| {
            match tori_coincide(r1.data(), r2.data(), band) {
                TorusCoincidence::One(_) => return Err(TorusPoseRefusal::Coincident),
                TorusCoincidence::Undecided(diag) => return Err(undecided_symmetry(diag)),
                TorusCoincidence::Apart { .. } => {}
            }
            // Both balls hold the section: the smaller is the tighter
            // reach, and where the comparison is not decided either
            // serves.
            let (b1, b2) = (r1.ball(), r2.ball());
            let second_smaller = match geom_core::k_stats::decide(
                TorusPairRead::SmallerBall,
                Margin::of(b2.radius() - b1.radius()),
                band,
            ) {
                Ok(Sign::Negative) => true,
                Ok(Sign::Positive | Sign::Zero) | Err(_) => false,
            };
            let (large, small, ball) = if second_smaller {
                (r1, r2, b2)
            } else {
                (r2, r1, b1)
            };
            let (c2, a2) = (small.center, small.axis);
            // The centre's height is read off `c2` itself, which the turn
            // onto the torus axis lifts by its station from the pivot
            // times `1 − cos`, at most `sin²`.
            let turn = |t: &Turn<T>| (c2 - t.at).dot(a2.get()).abs() * t.tilt.powi(2);
            let axes = axis_pose(
                large.frame().axis_line(),
                small.frame().axis_line(),
                turn,
                ball,
                band,
            );
            // From the first's axis to the second's.
            let axes = match axes {
                AxisPose::Parallel { e, toward, slack } if !second_smaller => AxisPose::Parallel {
                    e,
                    toward: -toward,
                    slack,
                },
                axes => axes,
            };
            Ok(Self {
                rings: [r1, r2],
                ball,
                axes,
            })
        })())
    }
}

/// The two tube circles of coaxial tori, in the half-plane where the
/// first's centre is `(R₁, 0)`. The centres' height apart is the mean of
/// it along either axis, so the two orders read one number.
fn coaxial_tubes<T: Decide>([r1, r2]: [Ring<T>; 2]) -> ([Point2<T>; 2], Circles<T>) {
    let between = r2.center - r1.center;
    let (along, across) = (between.dot(r1.axis.get()), between.dot(r2.axis.get()));
    let mean = (along.abs() + across.abs()) * T::from_f64(0.5);
    let z2 = along.select_le_zero(-mean, mean);
    let centers = [
        Point2::new(r1.big_r(), T::zero()),
        Point2::new(r2.big_r(), z2),
    ];
    let apart = (centers[1] - centers[0]).norm();
    (centers, Circles::new(apart, r1.r(), r2.r()))
}

/// A coaxial pair's tube rows, read across the axis pose's `slack`: the
/// first `Zero` or both definite, with the row that answered.
fn coaxial_tube_rows<T: Decide>(
    rings: [Ring<T>; 2],
    slack: T,
    band: Band,
) -> Result<(TorusPairRead, (Sign, MarginDiag)), TorusPoseRefusal> {
    let (_, tubes) = coaxial_tubes(rings);
    let mut tube = None;
    for (row, m) in [
        (TorusPairRead::TubeReach, tubes.reach()),
        (TorusPairRead::TubeNest, tubes.internal()),
    ] {
        let read = decide_across_reported([row, floor_of(row)], m, slack, band)
            .map_err(|e| undecided_gap(e.erased()))?;
        match (read.0, tube) {
            (Sign::Zero, _) => {
                tube = Some((row, read));
                break;
            }
            (Sign::Negative, _) => tube = Some((row, read)),
            (Sign::Positive, None) => tube = Some((row, read)),
            (Sign::Positive, Some(_)) => {}
        }
    }
    Ok(tube.unwrap_or_else(|| unreachable!("two rows were read")))
}

/// **The parallel two coaxial tori touch along**: the contact point of
/// their tube circles in the half-plane, external and internal alike
/// ([`geom_core::CirclesAt::contact`]), swept about the axis: on the
/// first tube, and off the second by the tube row's own margin.
///
/// # Errors
///
/// [`SectionError::Size`] where the contact's distance from the axis is
/// no size: it lies on the first tube circle, at least `R − r` off the
/// axis in real numbers, which no row decides at the contact.
fn tori_tangent_parallel<T: Decide>(rings: [Ring<T>; 2]) -> Result<Curve3<T>, SectionError> {
    let ([c1, c2], tubes) = coaxial_tubes(rings);
    let p = tubes.at(c1, c2).contact();
    let rho = crate::intersect::section_size(p.x, "tangent parallel's radius")?;
    Ok(rings[0].parallel(rho, p.y))
}

/// The parallel a pair is tangent along, with the margins that decided it.
type Touch<T> = Option<(Curve3<T>, MarginDiag)>;

/// **The parallel two coaxial tori are tangent along**, with the margins
/// that decided it, the coaxiality's and the tube row's jointly; `None`
/// for tori in any other pose, for two records of one torus, and for a
/// pair that is not two tori. Beside it, how their axes stand. Off a common axis
/// it reads no gap between the tubes, so an undecided one refuses nothing here.
///
/// # Errors
///
/// A coaxiality or a tube row in band, and [`tori_tangent_parallel`]'s.
pub(super) fn coaxial_tori_tangent<T: Decide>(
    a: &Surface<T>,
    b: &Surface<T>,
    band: Band,
) -> Result<(Touch<T>, Axes), SectionError> {
    let read = match ToriAxes::read(a, b, band) {
        None | Some(Err(TorusPoseRefusal::Coincident)) => return Ok((None, Axes::Unsaid)),
        Some(read) => read?,
    };
    match read.axes {
        AxisPose::Coaxial { slack, margin } => {
            let (_, (sign, tube)) = coaxial_tube_rows(read.rings, slack, band)?;
            if sign != Sign::Zero {
                return Ok((None, Axes::One));
            }
            let circle = tori_tangent_parallel(read.rings)?;
            Ok((Some((circle, margin.jointly(tube))), Axes::One))
        }
        AxisPose::Undecided(diag) => Err(SectionError::Escalated(crate::SectionMargin::pose(diag))),
        AxisPose::Parallel { .. } | AxisPose::Other => Ok((None, Axes::Two)),
    }
}

impl<T: Decide> TorusTorusPose<T> {
    /// **Decides the pose of two tori**: whether
    /// they are one surface ([`tori_coincide`]); the axis pose of the
    /// second over the smaller ball; a coaxial pair's tube rows, or the
    /// critical gap's sweep on either core.
    ///
    /// # Errors
    ///
    /// [`TorusPoseRefusal`]; another pair is `None`.
    pub fn decide(
        a: &Surface<T>,
        b: &Surface<T>,
        band: Band,
    ) -> Option<Result<Self, TorusPoseRefusal>> {
        let read = ToriAxes::read(a, b, band)?;
        Some((|| {
            let ToriAxes { rings, ball, axes } = read?;
            let (stance, gap) = match axes {
                AxisPose::Coaxial { slack, margin } => {
                    let (row, tube) = coaxial_tube_rows(rings, slack, band)?;
                    (
                        TtStance::Coaxial {
                            coaxial: margin,
                            tube,
                        },
                        closed_gap(row, tube, None),
                    )
                }
                AxisPose::Parallel { e, toward, slack } => (
                    TtStance::Parallel { e, toward, slack },
                    torus_gap(rings, band)?,
                ),
                AxisPose::Undecided(diag) => return Err(undecided_symmetry(diag)),
                AxisPose::Other => (TtStance::General, torus_gap(rings, band)?),
            };
            Ok(Self {
                first: a.clone(),
                second: b.clone(),
                rings,
                ball,
                stance,
                gap,
            })
        })())
    }

    /// **The parallel the coaxial tangency touches along**, where the pose
    /// is coaxial and its tube row decided `Zero`; `None` for every other
    /// pose.
    ///
    /// # Errors
    ///
    /// [`SectionError::Size`], as [`SphereTorusPose::tangent_parallel`].
    pub(crate) fn tangent_parallel(&self) -> Result<Option<Curve3<T>>, SectionError> {
        match self.stance {
            TtStance::Coaxial { tube, .. } if tube.0 == Sign::Zero => {
                tori_tangent_parallel(self.rings).map(Some)
            }
            _ => Ok(None),
        }
    }

    /// The two surfaces in the order the pose was asked of.
    pub fn operands(&self) -> (&Surface<T>, &Surface<T>) {
        (&self.first, &self.second)
    }

    /// Both tori, guarded, in order.
    pub fn rings(&self) -> [Ring<T>; 2] {
        self.rings
    }

    /// The smaller torus's ball, which holds the section: the one the
    /// axis pose was read over.
    pub fn ball(&self) -> ExtentBall<T> {
        self.ball
    }

    /// How the second stands to the first.
    pub fn stance(&self) -> TtStance<T> {
        self.stance
    }

    /// The critical gap.
    pub fn gap(&self) -> TorusGap<T> {
        self.gap
    }

    /// The tangency the pose decided, if any.
    pub fn tangency(&self) -> Option<ZeroVerdict> {
        self.gap.tangency()
    }
}

/// A coaxial tube row's floor row.
fn floor_of(row: TorusPairRead) -> TorusPairRead {
    match row {
        TorusPairRead::TubeReach => TorusPairRead::TubeReachFloor,
        _ => TorusPairRead::TubeNestFloor,
    }
}

/// **The torus × torus gap, read on either core**: the critical values
/// of the distance between two core circles are the same whichever is
/// swept, so each sweep's verdict is a certificate of the pair's, and
/// the two never disagree. The first core is swept against the second;
/// where that does not answer, the second against the first, and only where
/// neither answers does the gap refuse. The verdict therefore does not depend
/// on the order the pair was asked in: an order whose first sweep decides finds
/// what the other order's sweeps find, one of them deciding.
///
/// The record says so too: where the second answers, the first leaves nothing,
/// since a box may take the second where its members take the first. Where
/// neither does, both leave what they read.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, whole: one core's sweep is spliced whole unless the other core answers the same gap (ledger row F85)"
)]
fn torus_gap<T: Decide>([a, b]: [Ring<T>; 2], band: Band) -> Result<TorusGap<T>, TorusPoseRefusal> {
    let on = |a: Ring<T>, b: Ring<T>| swept(a, circle(b), [a.r(), b.r()], &TT_GAP, band);
    let first = geom_core::k_stats::sealed(|| on(a, b));
    if first.look().is_ok() {
        return first.splice();
    }
    let second = geom_core::k_stats::sealed(|| on(b, a));
    if second.look().is_ok() {
        let _unanswered = first.dropped_under("F85");
        return second.splice();
    }
    let (first, second) = (first.splice(), second.splice());
    first.or_else(|first| second.map_err(|second| said(first, second)))
}

/// What two walks of one question that both stopped say: the first's
/// refusal, but where it spent its cells and the second met its floor, the
/// floor.
fn said(first: TorusPoseRefusal, second: TorusPoseRefusal) -> TorusPoseRefusal {
    match first {
        TorusPoseRefusal::Spent(_) => second,
        first => first,
    }
}

fn circle<T: Real>(ring: Ring<T>) -> Spine<T> {
    Spine::Circle {
        axis: ring.frame().axis_line(),
        radius: ring.big_r(),
    }
}

/// The torus × torus section over its decided pose: a coaxial pose's
/// tangent parallel is listed, and its tangency stands among the
/// verdicts, only where `region` is not decided clear of it
/// ([`tangent_parallel_component`]).
pub(super) fn torus_torus<T: Decide>(
    pose: TorusTorusPose<T>,
    region: Option<ExtentBall<T>>,
    band: Band,
) -> Result<PairSection<T>, SectionError> {
    let [r1, r2] = pose.rings;
    let mut decided = Vec::new();
    let (components, listed) = match (pose.stance, pose.gap) {
        (TtStance::Coaxial { coaxial, tube }, _) => {
            decided.push(ZeroVerdict {
                decision: SectionDecision::Coincidence(Coincident::TorusTorus),
                margin: coaxial,
            });
            let (loops, listed) = match tube.0 {
                Sign::Positive => {
                    let z2 = (r2.center - r1.center).dot(r1.axis.get());
                    let loops = crossing_parallels(r1, (r2.big_r(), z2, r2.r()), [true, true])?;
                    (loops, true)
                }
                Sign::Zero => {
                    tangent_parallel_component(pose.tangent_parallel()?, [true, true], region, band)
                }
                Sign::Negative => (Vec::new(), true),
            };
            (Components::Counted(loops), listed)
        }
        (TtStance::Parallel { e, toward, slack }, TorusGap::Transverse) => {
            let h = (r2.center - r1.center).dot(r1.axis.get());
            let parts = torus_arms::parallel_torus_arm(
                r1.frame().axis_line(),
                [r1.radii(), r2.radii()],
                h,
                (e, slack),
                toward,
                band,
            )
            .map_err(pinched)?;
            (Components::Counted(parts), true)
        }
        (TtStance::Parallel { .. } | TtStance::General, TorusGap::Tangent { .. }) => (
            Components::Counted(vec![tangent_component(None, [false, false])]),
            true,
        ),
        (TtStance::General, TorusGap::Transverse) => (Components::Marched, true),
    };
    decided.extend(super::where_reached(pose.tangency(), listed));
    Ok(PairSection {
        lever: crate::uniform_curvature_arm(&pose.first)
            .min(crate::uniform_curvature_arm(&pose.second)),
        pose: PairPose::TorusTorus(pose),
        decided,
        components,
        nodes: Vec::new(),
        node_sets: Vec::new(),
        joints: Vec::new(),
    })
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod unordered_rows {
    use super::{SectionError, TorusPoseRefusal, arm_refused, said, undecided_gap};
    use crate::pair_section::torus_arms::{TorusArmRead, ordered_side_as};
    use geom_core::Band;

    /// **Of a pair's two orders, one at its floor speaks for one that spent
    /// its cells**, whichever ran first. Mutant: the first's word kept.
    #[test]
    fn a_floor_in_either_order_is_said_over_a_spent_cap() {
        let floor = undecided_gap(geom_core::Indeterminate {
            margin: geom_core::MarginDiag::value(5e-9),
            band: Band::new(1e-9, 1e-8).unwrap(),
            predicate: geom_core::test_support::StandIn::Reading.erased(),
            terminal_sliver: false,
        });
        let spent = TorusPoseRefusal::Spent(crate::SpanCap::Halvings.ran_out());
        assert_eq!(said(spent.clone(), floor.clone()), floor);
        assert_eq!(said(floor.clone(), spent.clone()), floor);
        assert_eq!(said(spent.clone(), spent.clone()), spent);
    }

    /// **An unordered crossing reads by its side's margin**: decided
    /// `Zero` it is the crossing unordered, in band; undecided it is the
    /// value's escalation, carrying its diagnostics. Red if the undecided
    /// side collapses back into `Unordered`, or a decided side reads as an
    /// escalation.
    #[test]
    fn an_unordered_crossing_reads_by_its_sides_margin() {
        let band = Band::new(1e-9, 1e-8).unwrap_or_else(|_| unreachable!("a valid band"));
        let read = |margin: f64| {
            ordered_side_as(TorusArmRead::SquareFoldHalf, margin, band).map_err(arm_refused)
        };
        assert_eq!(read(1.0), Ok(true), "a side decided positive");
        assert_eq!(read(-1.0), Ok(false), "a side decided negative");
        assert!(
            matches!(read(0.0), Err(SectionError::Unordered { predicate }) if predicate == TorusArmRead::SquareFoldHalf.erased()),
            "a side decided zero is unordered: {:?}",
            read(0.0)
        );
        assert!(
            matches!(read(5e-9), Err(SectionError::Escalated(diag)) if diag.predicate == TorusArmRead::SquareFoldHalf.erased()),
            "a side in band escalates on its margin: {:?}",
            read(5e-9)
        );
    }

    /// **An undecided side says whose question it was**, and no other
    /// escalation does. Red if a reader of it cannot tell a crossing from
    /// an undecided tangency.
    #[test]
    fn an_undecided_side_is_named_as_a_crossings() {
        let band = Band::new(1e-9, 1e-8).unwrap_or_else(|_| unreachable!("a valid band"));
        let named = |predicate: TorusArmRead, margin: f64| {
            ordered_side_as(predicate, margin, band)
                .map_err(arm_refused)
                .err()
                .and_then(|e| e.crossing_side_undecided())
        };
        for predicate in [TorusArmRead::SquareFoldHalf, TorusArmRead::SquareEdgeOver] {
            for margin in [5e-9, -5e-9] {
                assert_eq!(
                    named(predicate, margin),
                    Some(predicate.erased()),
                    "{margin:e}"
                );
            }
            assert_eq!(named(predicate, 1.0), None, "a decided side");
        }
        assert_eq!(named(TorusArmRead::SquareTube, 5e-9), None);
    }
}
