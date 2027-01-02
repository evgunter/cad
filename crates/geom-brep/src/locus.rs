//! **The closed-form tangent locus** — the DEV-1 witness lane: the
//! contact line of a tangent carrier pair, for exactly the
//! configurations whose locus is closed-form. Every numeric decision is
//! a named row through `dihedral::decide`.

use crate::intersect::SectionPoseRead;
use crate::pair_section::cylinders::CcDecision;
use geom::Surface;
use geom_core::{
    Band, Decide, Decided, Indeterminate, Margin, MarginDiag, Point3, Real, Sign, UnitVec3, Vec3,
};

use crate::dihedral::{decide, decide_reported};
use crate::extent::{ExtentBall, Reach};
use crate::intersect::{
    ParallelAxes, PlaneCylinder, RuledFrame, RuledSection, cylinder_axes_parallel_reported,
    parallel_axes_at, parallel_cylinder_gap_reported, parallel_swing, ruled_gap, ruled_parallel,
    ruled_section,
};
use crate::shared_curves::{CurveKind, curve_kinds};
use geom_core::k_stats::decide_across_reported;

geom_core::decisions! {
    /// Where two faces' carriers touch, and which side the touch is on.
    pub enum LocusRead {
        /// A face stands clear of the other carrier.
        FaceClear,
        /// Two parallel cylinders' axes stand apart, which gives the
        /// touch its direction.
        Side,
        /// The cross-section has a direction across the locus.
        Across,
        /// Two parallel cylinders touch from inside.
        InternalGap,
        /// The internal gap's reading from below.
        InternalGapFloor,
        /// Two walls on parallel axes, one of them elliptic, cross where
        /// their sections meet.
        WallsCross,
        /// The line that two walls are read to touch along is the one placed
        /// beside a print, and not another that they touch along.
        WallsTouchBeside,
    }
}

/// **The certified-lane tangent LOCUS** (M9-2, the M9-1 PR-2 DEV-1
/// ruling): the closed-form contact line of a tangent carrier pair,
/// for exactly the configurations whose locus IS closed-form — a
/// plane and a cylinder tangent along a ruling, and two PARALLEL
/// cylinders tangent along the line between closest generators, each
/// cylinder round or elliptic.
///
/// Its consumers are `topo`'s: the flush detector's `Tangent` arm (a
/// tangency finding without a locus is one the verifier cannot check)
/// and every at-rest verification that mints the witness a `Tangent`
/// declaration is verified along.
///
/// Such a line is [`crate::SharedCurveTag::Sided`], and built here alone.
#[derive(Clone, Copy, Debug)]
pub enum TangentLocus<T: Real> {
    /// The tangent line: `origin + t·dir`, `dir` unit (both certified
    /// carriers are ruled along it).
    #[non_exhaustive]
    Line {
        /// The locus: a point on it and its direction (the shared
        /// ruling / axis direction).
        line: geom::Line<T>,
        /// The margin that decided the two surfaces tangent: the gap
        /// row's Zero.
        gap: MarginDiag,
    },
}

crate::door_margin::door_margin! {
    /// What a tangent locus left undecided ([`TangentLocusError::Escalated`]).
    LocusMargin
}

impl TangentLocusError {
    /// An undecided reading of whether, and where, two surfaces touch.
    const fn undecided(reading: Indeterminate) -> Self {
        Self::Escalated(LocusMargin::of(reading))
    }
}

/// Typed refusal of [`tangent_locus`] (closed enum, D3 style).
#[derive(Debug)]
pub enum TangentLocusError {
    /// A margin landed in the sliver band.
    Escalated(LocusMargin),
    /// The pair is definitely NOT tangent: `apart` distinguishes the
    /// definite-clearance side from the definite-crossing side. On
    /// `LocusRead::FaceClear` ([`tangent_locus_of_faces`]) it is the
    /// two faces that are definitely apart, one standing clear of the
    /// other's carrier across an in-band locus; the carriers may touch
    /// elsewhere.
    NotTangent {
        /// `true`: definite clearance; `false`: definite crossing.
        apart: bool,
        /// The row whose definite verdict refused the tangency.
        predicate: geom_core::Predicate,
        /// That row's reading.
        decided: Decided,
    },
    /// Two walls on parallel axes, one of them elliptic, whose sections
    /// meet nowhere: definitely not tangent, with no one margin that says
    /// how far apart ([`crate::curve_pair::meet`] found no meeting).
    NoMeeting,
    /// The configuration is outside the closed-form lane (kinds other
    /// than [`LocusKinds::ClosedForm`]'s, or a non-parallel
    /// axis relation): outside the lane no closed-form locus is
    /// demanded, and none is ever sampled.
    Unsupported {
        /// Why the configuration has no closed-form locus.
        what: &'static str,
        /// The definite reading that says so, where one does; `None` where
        /// no reading of the pair is built, and for two walls on axes that
        /// are not parallel, one of them elliptic.
        crossed: Option<Crossed>,
    },
    /// The pair is the lane's and its reading did not finish: whether the
    /// two are tangent is not decided, and a caller refuses.
    Unread {
        /// What did not read.
        what: &'static str,
    },
}

/// The closed-form tangent locus of two carriers (see
/// [`TangentLocus`]). Kind dispatch is structural; every numeric
/// decision is a named three-outcome row, and the tangency itself is
/// the section classifiers' verdict, read through their own rows:
///
/// - **plane×cylinder** is [`crate::plane_cylinder_section`]'s
///   axis-in-plane lane at `reach`, read at its pivot on the axis
///   ([`Reach::foot_on`]) and levered from there: `SectionPoseRead::PlaneCylinderParallel` (a
///   definite tilt is `Unsupported`) then `SectionPoseRead::PlaneCylinderGap`
///   (`TangentLine` mints its ruling, `ParallelLines` crosses, `Empty`
///   clears). A tilt moves
///   the ruling by its angle times the distance from the foot, so the
///   axis row reads the displacement it induces across the faces the
///   locus is consumed on, and the gap row decides the gap and that
///   displacement as one sum: the ruling it mints stands within one
///   zero band of the carriers across the faces, and the `Tangent`
///   table then verifies it sample by sample.
/// - **plane×elliptic cylinder** is the same arm at the section's support
///   along the plane's normal, and its line the ruling the plane touches;
/// - **two walls on parallel axes, one elliptic**, read the axes row and then
///   where their coplanar sections meet: a touch of the two conics is the
///   line, a crossing none, and a touch beside a crossing `Unread`, since
///   it is a tangency that the contract below does not hold of;
/// - **parallel cylinders** read [`crate::cylinder_cylinder_section`]'s
///   rows at `reach` as it does, in either order:
///   `CcDecision::Parallel`, then `CcDecision::ParallelGap`, the external margin
///   `r1 + r2 − d` with the tilt beside it (Zero mints the ruling,
///   Negative clears). Where the walls cross that margin's way,
///   `LocusRead::InternalGap` reads `|r1 − r2| − d` the same way —
///   an internal tangency, which no section classifier holds — and
///   `LocusRead::Side` places its generator.
///
/// Either arm's tangency needs both rows Zero, so where the axis row is
/// in band and the gap row still decides a crossing or a clearance, the
/// pair is `NotTangent` on that row: a definite verdict answers before
/// an in-band one ([`definite_over_in_band`]).
///
/// `reach` is the declared pair's consumed extent, the one `topo`'s
/// carrier-pair doors lever their ladder at.
///
/// **CONTRACT — the separation invariant** (consumed by the reduce
/// sweep's declared-cover rung): every configuration this lane mints
/// a locus for has each carrier wholly in ONE closed residual
/// half-space of the other — a plane tangent to a cylinder has the
/// whole cylinder on one side; each of two externally (or
/// internally) tangent parallel cylinders is one-signed against the
/// other — so an on-carrier edge under a verified declaration never
/// crosses the partner surface. A new arm may NOT land here without
/// restating its own residual-sign story.
///
/// **Two walls on parallel axes, one of them elliptic, do not keep it.**
/// Their sections may touch at one point and cross at two others, and the
/// arm answers the touch: beside the line each carrier is on one side of
/// the other, and away from it neither need be. So a locus of this arm is
/// no evidence for the declared-cover rung, which must read the crossings
/// itself before it takes the pair. No Boolean reaches it: the roster
/// admits no cut of an elliptic wall
/// (`work/lathe/a-boolean-cuts-no-elliptic-cylinder-wall.md`). A plane
/// that touches an elliptic cylinder does keep it, the section being
/// convex.
///
/// **A coaxial pair's circle is read elsewhere**
/// ([`crate::coaxial_tangent`]: a cylinder or a cone and a sphere, and a
/// sphere, a cylinder, a cone, a plane or a torus and a torus, from the
/// pose rows the section classifier decides with), and satisfies this
/// contract too. Coaxial surfaces of revolution meet where their meridian
/// profiles meet, and two tangent circles, or a circle and a tangent
/// line, meet in the meridian half-plane once, so each carrier lies in
/// one closed residual half-space of the other (a cone's profile is two
/// rays, and the pair is given only where the partner is clear of the
/// second): at the coaxial cylinder × sphere tangency,
/// `R = r`, the sphere in the cylinder's non-positive half-space and the
/// cylinder in the sphere's non-negative one, opposite orientations per
/// direction, which the contract allows (the internally tangent parallel
/// cylinder pair the `|r1 − r2|` fallback admits has the same structure);
/// both halves are pinned by
/// `crates/topo/tests/verbs_cylsph_tangent_residuals.rs`.
///
/// # Errors
///
/// [`TangentLocusError`] — escalation, definite non-tangency, or a
/// configuration outside the closed-form lane.
pub fn tangent_locus<T: geom::StoresFoot>(
    a: &geom::Surface<T>,
    b: &geom::Surface<T>,
    reach: ExtentBall<T>,
    band: Band,
) -> Result<TangentLocus<T>, TangentLocusError> {
    locus_of(
        a,
        b,
        reach,
        band,
        None::<fn(Point3<T>, UnitVec3<T>) -> [Option<(T, T)>; 2]>,
    )
}

/// **What the lane can say of two carriers from their kinds alone**
/// ([`tangent_locus_kinds`]): whether they can touch along a line, and
/// whether the lane reads it. Three answers and not a `bool`, so that a
/// pair no arm reads is never taken for one that has no touch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocusKinds {
    /// [`tangent_locus`] has an arm for the pair.
    ClosedForm,
    /// No two carriers of these kinds touch along a line: one of them
    /// holds no line, or both are planes, which are one plane, or cross, or
    /// are apart.
    NoLine,
    /// They may touch along a line, and no arm reads it: whether they do is
    /// not decided.
    Unread(LocusGap),
}

/// The kind that leaves a pair [`LocusKinds::Unread`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LocusGap {
    /// A cone, tangent along its generator.
    Cone,
    /// A spline or a fitted surface, which may hold a line anywhere.
    Spline,
}

/// **Whether carriers of kinds `a` and `b` can touch along a line, and
/// whether the lane reads it.** Every kind is named, so a new one does not
/// compile until it is placed.
#[must_use]
pub fn tangent_locus_kinds(a: geom::SurfaceKind, b: geom::SurfaceKind) -> LocusKinds {
    use geom::SurfaceKind as K;
    /// What a kind holds of lines.
    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Holds {
        Plane,
        Wall,
        NoLine,
        Unread(LocusGap),
    }
    let ruling = |kind: &CurveKind| matches!(kind, CurveKind::Ruling | CurveKind::EllipticRuling);
    if curve_kinds(a, b).iter().any(ruling) {
        return LocusKinds::ClosedForm;
    }
    let holds = |kind| match kind {
        K::Plane => Holds::Plane,
        K::Cylinder | K::EllipticCylinder => Holds::Wall,
        K::Sphere | K::Spheroid | K::Torus | K::Spindle => Holds::NoLine,
        K::Cone => Holds::Unread(LocusGap::Cone),
        K::Nurbs | K::Approx => Holds::Unread(LocusGap::Spline),
    };
    match (holds(a), holds(b)) {
        (Holds::NoLine, _) | (_, Holds::NoLine) | (Holds::Plane, Holds::Plane) => {
            LocusKinds::NoLine
        }
        (Holds::Unread(LocusGap::Spline), _) | (_, Holds::Unread(LocusGap::Spline)) => {
            LocusKinds::Unread(LocusGap::Spline)
        }
        (Holds::Unread(LocusGap::Cone), _) | (_, Holds::Unread(LocusGap::Cone)) => {
            LocusKinds::Unread(LocusGap::Cone)
        }
        (Holds::Plane | Holds::Wall, Holds::Plane | Holds::Wall) => {
            unreachable!("`curve_kinds` lists a ruling for a wall and a plane, and for two walls")
        }
    }
}

/// **The line that [`tangent_locus`] gives if the pair is tangent**, placed
/// and not read; `None` for kinds outside the lane. Two cylinders may touch
/// from outside or one within the other: the line is the one of the two
/// that they stand nearer to. Two walls of which one is elliptic may touch
/// along several, and the line is the one beside `at`
/// ([`placed_touch_of_walls`]).
pub(crate) fn placed_tangent_line<T: Decide>(
    a: &geom::Surface<T>,
    b: &geom::Surface<T>,
    at: Point3<T>,
    reach: ExtentBall<T>,
) -> Option<geom::Line<T>> {
    let reach = &Reach::Ball(reach);
    let Some(pending) = Pending::of(a, b, reach) else {
        return placed_touch_of_walls((a, b), at, reach);
    };
    Some(match pending {
        Pending::PlaneCylinder { pc, frame, .. } => geom::Line {
            origin: frame.o - pc.n * frame.gap_signed,
            dir: pc.a,
        },
        Pending::PlaneElliptic { touch, .. } => geom::Line {
            origin: touch.on_the_wall(),
            dir: touch.pc.a,
        },
        Pending::Cylinders {
            radii: (r1, r2),
            lines: (line1, _),
            axes: ParallelAxes { foot1, d_vec, d },
            ..
        } => {
            let one = T::one();
            let outside = (r1 + r2 - d).abs();
            let within = ((r1 - r2).abs() - d).abs();
            // Within, it is on the far side of the narrower one's axis.
            let far = (r1 - r2).select_le_zero(-one, one);
            let side = (outside - within).select_le_zero(one, far);
            geom::Line {
                origin: foot1 + d_vec.normalize() * (side * r1),
                dir: line1.dir,
            }
        }
    })
}

/// [`tangent_locus`] of two faces on `a` and `b`, whose extents settle
/// an in-band reading: `extents` gives how far each face runs either way
/// from a point along a unit direction, `(least, greatest)`, padded,
/// `a`'s first (`None` where a face's extent does not read).
///
/// That contract is the caller's to keep: an extent narrower than its
/// face reads a reaching face clear, and nothing here can tell, since
/// the lane holds the carriers and not the faces. `topo` keeps it by
/// the kernel's one face cover, read from the point along the direction.
///
/// The carriers are read across `reach`, which encloses both faces,
/// so an in-band reading is the carriers'. Where it escalates, the
/// lane asks whether the faces reach the locus at all: a face whose
/// extent across the locus stands far enough off it lies definitely
/// clear of the other carrier, and the pair is `NotTangent { apart }`
/// on `LocusRead::FaceClear`, the escalation superseded
/// ([`Section::faces_clear`]).
///
/// # Errors
///
/// As [`tangent_locus`].
pub fn tangent_locus_of_faces<T: geom::StoresFoot>(
    a: &geom::Surface<T>,
    b: &geom::Surface<T>,
    reach: ExtentBall<T>,
    band: Band,
    extents: impl FnOnce(Point3<T>, UnitVec3<T>) -> [Option<(T, T)>; 2],
) -> Result<TangentLocus<T>, TangentLocusError> {
    locus_of(a, b, reach, band, Some(extents))
}

/// [`tangent_locus_of_faces`], or [`tangent_locus`] with no `extents`:
/// then no cross-section is read.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, a-ladder-that-answers-past-a-kept-rung-leaves-the-kept-rungs-verdicts-on-the-node: the closed-form locus, then the section's face clearance read only behind its escalation: a clearance that refuses the tangency supersedes the escalation"
)]
fn locus_of<T: geom::StoresFoot>(
    a: &geom::Surface<T>,
    b: &geom::Surface<T>,
    reach: ExtentBall<T>,
    band: Band,
    extents: Option<impl FnOnce(Point3<T>, UnitVec3<T>) -> [Option<(T, T)>; 2]>,
) -> Result<TangentLocus<T>, TangentLocusError> {
    // The witness reads the ball its callers hand it
    // (`crate::extent`'s module docs).
    let reach = &Reach::Ball(reach);
    let read = geom_core::k_stats::sealed(|| closed_form_locus(a, b, reach, band));
    match read.look() {
        (Some(pending), Err(TangentLocusError::Escalated(_))) if extents.is_some() => {
            // The section is read only behind an escalation. Its own
            // readings decide the answer only through a face decided
            // clear, which is a verdict, so their escalations are never
            // what the outcome rests on.
            let clear = geom_core::k_stats::sealed(|| {
                extents
                    .zip(pending.section(reach, band))
                    .and_then(|(extents, section)| section.faces_clear(extents, band))
            })
            // This verdict is the answer's only record: a splice that dropped
            // it would let two runs answer differently unseen.
            .superseded();
            match clear {
                Some(decided) => {
                    let _in_band = read.superseded();
                    Err(TangentLocusError::NotTangent {
                        apart: true,
                        predicate: LocusRead::FaceClear.erased(),
                        decided,
                    })
                }
                None => read.splice().1,
            }
        }
        _ => read.splice().1,
    }
}

/// The two arms' readings, with what the pair's cross-section is read
/// from where it has one.
#[allow(clippy::type_complexity)]
fn closed_form_locus<T: geom::StoresFoot>(
    a: &geom::Surface<T>,
    b: &geom::Surface<T>,
    reach: &Reach<T>,
    band: Band,
) -> (
    Option<Pending<T>>,
    Result<TangentLocus<T>, TangentLocusError>,
) {
    let pending = Pending::of(a, b, reach);
    let read = match &pending {
        Some(Pending::PlaneCylinder { pc, frame, .. }) => plane_cylinder_locus(pc, frame, band),
        Some(Pending::Cylinders {
            radii, lines, axes, ..
        }) => {
            let swing = parallel_swing(reach, lines.0, lines.1, axes.d);
            cylinders_locus(*lines, *radii, axes, swing, reach, band)
        }
        Some(Pending::PlaneElliptic { touch, .. }) => {
            plane_cylinder_locus(&touch.pc, &touch.frame, band).map(|locus| {
                let TangentLocus::Line { line, gap } = locus;
                let origin = touch.on_the_wall();
                TangentLocus::Line {
                    line: geom::Line { origin, ..line },
                    gap,
                }
            })
        }
        // Two walls, one of them elliptic: two round ones are pending.
        None if a.section_radii().is_some() && b.section_radii().is_some() => {
            elliptic_walls_locus(a, b, reach, band).and_then(WallsTouch::separating)
        }
        None => Err(TangentLocusError::Unsupported {
            what: "the closed-form tangent-locus lane holds a plane and a cylinder, round or \
                   elliptic, and two cylinders on parallel axes only",
            crossed: None,
        }),
    };
    (pending, read)
}

/// **A plane against an elliptic cylinder, read as against a circular one**:
/// the plane stands off the wall as off the circular wall of the section's
/// support along its normal, on one axis, so the tilt and gap rows are the
/// plane×cylinder arm's at that radius.
struct EllipticTouch<T: Real> {
    pc: PlaneCylinder<T>,
    frame: RuledFrame<T>,
    /// The section's point farthest along the plane's normal, off the axis:
    /// it stands the support along the normal.
    crest: Vec3<T>,
    /// The semi-diameter conjugate to it, which the plane holds.
    along: T,
}

impl<T: Decide> EllipticTouch<T> {
    fn of(
        (q, n): (Point3<T>, Vec3<T>),
        (wall, section): (&geom::Frame<T>, geom::SectionAxes<T>),
        reach: &Reach<T>,
    ) -> Self {
        let (a, b) = (section.semi_u(), section.semi_v());
        let (p, r) = (a * wall.u_ref().dot(n), b * wall.v_ref().dot(n));
        let support = (p.powi(2) + r.powi(2)).sqrt();
        let pc = PlaneCylinder {
            q,
            n,
            o: wall.origin(),
            a: wall.axis_unit(),
            // A plane square to the axis has no support, and its tilt row,
            // which reads no radius, answers before the gap is read.
            r: geom_core::Size::new(support).unwrap_or_else(|_| section.greatest_radius().size()),
        };
        Self {
            frame: reach.ruled_pivot_lever(&pc),
            crest: (wall.u_ref() * (a * p) + wall.v_ref() * (b * r)) / support,
            along: a * b / support,
            pc,
        }
    }

    /// The wall's point that the plane touches, in the pivot's
    /// cross-section: the crest at the plane's own height.
    fn on_the_wall(&self) -> Point3<T> {
        self.frame.o - self.crest * (self.frame.gap_signed / self.pc.r.get())
    }
}

/// **The line beside `at` that two walls, one of them elliptic, are tangent
/// along if they are tangent there**, placed and not read; `None` where one
/// is no wall.
///
/// A wall has one ruling whose outward normal is a given direction. Where
/// two touch, those of one direction, or of it and its opposite, are one
/// line. So the line is of the direction in which the two rulings stand
/// apart along that direction alone, found by Newton's step from the wall's
/// normal at `at`. Each step squares the miss, and an edge that the walls do
/// touch along starts within its own tolerance of it: where the steps have
/// not settled there is no touch near `at`, and the line is read as any
/// other placed one is.
fn placed_touch_of_walls<T: Decide>(
    (a, b): (&Surface<T>, &Surface<T>),
    at: Point3<T>,
    reach: &Reach<T>,
) -> Option<geom::Line<T>> {
    // work-bound: unspendable — always run in full: the steps only place a line, which is read after
    const STEPS: usize = 6;
    let wall = |s: &Surface<T>| crate::elliptic_wall::Wall::of_surface(s, |x| x);
    let (one, two) = (wall(a)?, wall(b)?);
    let line = |s: &Surface<T>| s.frame().map(|frame| frame.axis_line());
    let (line1, line2) = (line(a)?, line(b)?);
    let axes = parallel_axes_at(reach, line1, line2);
    let along = line1.dir.get();
    let square = |v: Vec3<T>| (v - along * v.dot(along)).normalize();
    let mut n = square(crate::implicit::implicit_gradient(a, at));
    let facing = n.dot(crate::implicit::implicit_gradient(b, at));
    let sense = facing.select_le_zero(-T::one(), T::one());
    for _ in 0..STEPS {
        let ((off1, bend1), (off2, bend2)) = (one.ruling_facing(n), two.ruling_facing(n));
        let apart = axes.d_vec + off2 * sense - off1;
        let across = along.cross(n);
        let turn = apart.dot(across) / (bend1 - bend2 * sense + apart.dot(n));
        n = square(n + across * turn);
    }
    Some(geom::Line {
        origin: axes.foot1 + one.ruling_facing(n).0,
        dir: line1.dir,
    })
}

/// **Whether `touch`, a line that `wall` and another are tangent along, is
/// the one `placed` for them** ([`placed_touch_of_walls`]): how far it stands
/// from that along the wall, square to the ruling. A section is convex, so
/// that is nothing only at the ruling itself while the wall's normals at the
/// two face one way, and where they do not it is the whole distance.
pub(crate) fn touches_as_placed<T: Decide>(
    wall: &Surface<T>,
    (placed, touch): (&geom::Line<T>, &geom::Line<T>),
    band: Band,
) -> Result<bool, Indeterminate> {
    let normal = |at| crate::implicit::implicit_gradient(wall, at).normalize();
    let (here, there) = (normal(placed.origin), normal(touch.origin));
    let off = touch.origin - placed.origin;
    let aside = off.dot(placed.dir.get().cross(here)).abs();
    let whole = off.cross(placed.dir.get()).norm();
    let off = here.dot(there).select_le_zero(whole, aside);
    decide(LocusRead::WallsTouchBeside, Margin::of(off), band)
        .map(|sign| sign == Sign::Zero)
        .map_err(geom_core::Escalation::erased)
}

/// The line that two walls touch along, one of them elliptic, and whether they
/// cross along others.
pub(crate) struct WallsTouch<T: Real> {
    pub(crate) locus: TangentLocus<T>,
    pub(crate) crosses: bool,
}

impl<T: Real> WallsTouch<T> {
    /// [`tangent_locus`]'s answer: where the walls cross too, neither lies on
    /// one side of the other, which that lane's contract promises of every
    /// line that it states.
    fn separating(self) -> Result<TangentLocus<T>, TangentLocusError> {
        if self.crosses {
            return Err(TangentLocusError::Unread {
                what: "two walls that touch along one line and cross along others",
            });
        }
        Ok(self.locus)
    }
}

/// **The touch of two walls of which one is elliptic**, also where they cross
/// along other rulings: what an edge printed on the touch asks, and no
/// separation of the two ([`tangent_locus`]).
pub(crate) fn walls_touch<T: geom::StoresFoot>(
    a: &Surface<T>,
    b: &Surface<T>,
    reach: ExtentBall<T>,
    band: Band,
) -> Result<WallsTouch<T>, TangentLocusError> {
    elliptic_walls_locus(a, b, &Reach::Ball(reach), band)
}

/// **Two walls on parallel axes, one of them elliptic**: tangent along the
/// ruling through the point where their sections touch. The axes row is the
/// cylinder pair's; the sections are two coplanar conics, whose meetings the
/// curve-pair reader finds ([`crate::curve_pair::meet`]), and each is told a
/// touch from a crossing by the angle of the two walls there, levered at the
/// tighter bend.
///
/// A touch is answered though the two cross elsewhere, so this arm gives no
/// separation of the carriers (the contract on [`tangent_locus`]).
fn elliptic_walls_locus<T: geom::StoresFoot>(
    a: &geom::Surface<T>,
    b: &geom::Surface<T>,
    reach: &Reach<T>,
    band: Band,
) -> Result<WallsTouch<T>, TangentLocusError> {
    use crate::curve_pair::{MeetFault, Span, meet};
    let unread = |what| Err(TangentLocusError::Unread { what });
    let axis = |s: &geom::Surface<T>| s.frame().map(|f| f.axis_line());
    let (Some(line1), Some(line2)) = (axis(a), axis(b)) else {
        unreachable!("the arm matched two walls, which have frames")
    };
    let parallel = match cylinder_axes_parallel_reported(reach, line1, line2, band)
        .map_err(TangentLocusError::undecided)?
    {
        Decided {
            sign: Sign::Zero,
            margin,
            ..
        } => margin,
        Decided { .. } => {
            return Err(TangentLocusError::Unsupported {
                what: "two walls are tangent along a line only on parallel axes; on skew or \
                       crossing ones they touch, if anywhere, at points",
                // `Crossed::Skew` sends its pair to the point-touch reader,
                // which reads two circular cylinders alone.
                crossed: None,
            });
        }
    };
    let axes = parallel_axes_at(reach, line1, line2);
    let section = |wall: &geom::Surface<T>, at: Point3<T>| match *wall {
        Surface::Cylinder { frame, radius } => {
            geom::Curve3::Circle(geom::Circle::new(frame.with_origin(at), radius.size()))
        }
        Surface::EllipticCylinder { frame, section } => {
            geom::Curve3::Ellipse(section.ellipse(&frame.with_origin(at)))
        }
        _ => unreachable!("the arm matched two walls"),
    };
    let (one, other) = (section(a, axes.foot1), section(b, axes.foot1 + axes.d_vec));
    let turn = (T::zero(), T::tau());
    let met = match meet(&Span::new(&one, turn), &Span::new(&other, turn), band) {
        Ok(met) => met,
        Err(refused) => {
            return match refused.fault {
                MeetFault::Escalated(cause) | MeetFault::Touch(cause) => {
                    Err(TangentLocusError::undecided(cause))
                }
                _ => unread("where the sections of two walls on parallel axes meet"),
            };
        }
    };
    if met.shared.is_some() {
        return Err(TangentLocusError::Unsupported {
            what: "two walls of one section on one axis are one surface, and touch along no one \
                   line",
            crossed: None,
        });
    }
    let mut touch = None;
    let mut crossed = None;
    for at in &met.points {
        let normal = |s| crate::implicit::implicit_gradient(s, at.point).normalize();
        let sine = normal(a).cross(normal(b)).norm();
        // question-mark: not-a-search — every meeting of the two sections has to read: one in
        // band may be the touch, whatever the others are.
        let read = decide_reported(
            LocusRead::WallsCross,
            Margin::levered(sine, crate::curvature_arm::tighter_bend(a, b, at.point)),
            band,
        )
        .map_err(|e| TangentLocusError::undecided(e.erased()))?;
        if read.sign != Sign::Zero {
            crossed = Some(read);
        } else if touch.replace((at.point, read.margin)).is_some() {
            return unread("two walls tangent along two lines, of which the lane states one");
        }
    }
    match (touch, crossed) {
        (Some((origin, gap)), crossed) => Ok(WallsTouch {
            locus: TangentLocus::Line {
                line: geom::Line {
                    origin,
                    dir: line1.dir,
                },
                gap: gap.jointly(parallel),
            },
            crosses: crossed.is_some(),
        }),
        (None, Some(decided)) => Err(TangentLocusError::NotTangent {
            apart: false,
            predicate: LocusRead::WallsCross.erased(),
            decided,
        }),
        (None, None) => Err(TangentLocusError::NoMeeting),
    }
}

/// **Why the closed-form lane holds no line for two carriers it reads**,
/// where the reason is a definite reading
/// ([`TangentLocusError::Unsupported`]). It holds at every member of a box
/// that decides it, so the two touch along no curve at any.
#[derive(Clone, Copy, Debug)]
pub enum Crossed {
    /// A plane and a cylinder, round or elliptic, whose axis definitely
    /// leaves the plane's direction space (`SectionPoseRead::PlaneCylinderParallel` decided nonzero): the
    /// cylinder's normals are all square to its axis and the plane's is
    /// not, so the two are tangent nowhere, and the plane meets every
    /// ruling: the carriers cross.
    Tilted(Decided),
    /// Two circular cylinders whose axes are definitely not parallel
    /// (`CcDecision::Parallel` decided nonzero). Their normals are parallel
    /// only along the axes' common perpendicular, so they touch, if
    /// anywhere, at one point of it, the axes `r1 + r2` apart there;
    /// at `|r1 − r2|` they are tangent at that point and cross beside it.
    Skew,
}

/// The plane×cylinder arm on `frame`: the tilt row, then the gap row.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, whole: the axis reading is spliced whole, or handed on with what the gap says of it"
)]
fn plane_cylinder_locus<T: Decide>(
    pc: &PlaneCylinder<T>,
    frame: &RuledFrame<T>,
    band: Band,
) -> Result<TangentLocus<T>, TangentLocusError> {
    let gap = SectionPoseRead::PlaneCylinderGap.erased();
    let axis = geom_core::k_stats::sealed(|| ruled_parallel(frame, band));
    let parallel = match *axis.look() {
        Ok(parallel) => {
            let _ = axis.splice();
            parallel
        }
        Err(diag) => {
            return Err(definite_over_in_band(diag, axis, || {
                match ruled_gap(pc, frame, band) {
                    Ok((sign @ (Sign::Positive | Sign::Negative), margin)) => Some((
                        sign == Sign::Negative,
                        gap,
                        Decided {
                            sign,
                            margin,
                            predicate: gap,
                        },
                    )),
                    Ok((Sign::Zero, _)) | Err(_) => None,
                }
            }));
        }
    };
    match ruled_section(pc, frame, parallel, band).map_err(TangentLocusError::undecided)? {
        Some(RuledSection::TangentLine { line, gap }) => Ok(TangentLocus::Line { line, gap }),
        Some(RuledSection::ParallelLines { gap: decided, .. }) => {
            Err(TangentLocusError::NotTangent {
                apart: false,
                predicate: gap,
                decided,
            })
        }
        Some(RuledSection::Empty { gap: decided }) => Err(TangentLocusError::NotTangent {
            apart: true,
            predicate: gap,
            decided,
        }),
        None => Err(TangentLocusError::Unsupported {
            what: "plane×cylinder tangency is closed-form only along a ruling — \
                   the axis must lie in the plane's direction space",
            crossed: Some(Crossed::Tilted(parallel)),
        }),
    }
}

/// The parallel-cylinder arm, its axes read once at the feet (`axes`,
/// their `swing` across the reach): the axes row, then the gap rows.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, whole: the axis reading is spliced whole, or handed on with what the gap says of it"
)]
fn cylinders_locus<T: Decide>(
    lines: (geom::Line<T>, geom::Line<T>),
    (r1, r2): (T, T),
    axes: &ParallelAxes<T>,
    swing: T,
    reach: &Reach<T>,
    band: Band,
) -> Result<TangentLocus<T>, TangentLocusError> {
    let escalate = TangentLocusError::undecided;
    let (line1, line2) = lines;
    let a1 = line1.dir;
    // Each tangency below is one only with the axes parallel, so its
    // margin stands for both.
    let axis =
        geom_core::k_stats::sealed(|| cylinder_axes_parallel_reported(reach, line1, line2, band));
    let parallel = match *axis.look() {
        Ok(Decided {
            sign: Sign::Zero,
            margin,
            ..
        }) => {
            let _ = axis.splice();
            margin
        }
        Ok(Decided { .. }) => {
            let _ = axis.splice();
            return Err(TangentLocusError::Unsupported {
                what: "cylinder×cylinder tangency is closed-form only for PARALLEL \
                       axes (the generator line); skew/crossing axes are outside \
                       the lane",
                crossed: Some(Crossed::Skew),
            });
        }
        Err(diag) => {
            return Err(definite_over_in_band(
                diag,
                axis,
                || match parallel_cylinder_gaps((r1, r2), axes.d, swing, band) {
                    Ok(CylinderGap::NotTangent {
                        apart,
                        predicate,
                        decided,
                    }) => Some((apart, predicate, decided)),
                    Ok(CylinderGap::External(_) | CylinderGap::Internal(_)) | Err(_) => None,
                },
            ));
        }
    };
    let &ParallelAxes {
        foot1,
        d_vec: w,
        d: dist,
    } = axes;
    match parallel_cylinder_gaps((r1, r2), dist, swing, band).map_err(escalate)? {
        CylinderGap::External(gap) => Ok(TangentLocus::Line {
            line: geom::Line {
                origin: foot1 + w.normalize() * r1,
                dir: a1,
            },
            gap: gap.jointly(parallel),
        }),
        CylinderGap::NotTangent {
            apart,
            predicate,
            decided,
        } => Err(TangentLocusError::NotTangent {
            apart,
            predicate,
            decided,
        }),
        CylinderGap::Internal(gap) => {
            // Internal tangency: the smaller cylinder rests inside the
            // larger; the generator sits on the offset direction at the
            // LARGER radius from the larger axis. With coaxial axes
            // (dist in the zero band AND radii in the zero band) the
            // locus direction is ill-posed — refuse typed.
            match decide(LocusRead::Side, Margin::of(dist), band)
                .map_err(|e| escalate(e.erased()))?
            {
                Sign::Positive => {}
                _ => {
                    return Err(TangentLocusError::Unsupported {
                        what: "coaxial equal-radius cylinders have no isolated tangent \
                               generator (conformal contact is Rest, not Tangent)",
                        crossed: None,
                    });
                }
            }
            // Which cylinder contains which decides the generator's
            // side (derived: with ŵ = o1→o2 and |w| = |r1 − r2|, the
            // touch point is P = o1 + ŵ·r1 when r1 > r2 — c2 inside
            // c1 — and P = o1 − ŵ·r1 when r1 < r2, both from
            // collinearity of P, o1, o2 with |P−o1| = r1, |P−o2| = r2).
            // The side is DECIDED, never an evaluation-lane comparison.
            let Some(side) = decide(LocusRead::Side, Margin::of(r1 - r2), band)
                .map_err(|e| escalate(e.erased()))?
                .nonzero()
            else {
                return Err(TangentLocusError::Unsupported {
                    what: "equal-radius internal tangency contradicts the definite axis offset \
                           — no closed-form generator",
                    crossed: None,
                });
            };
            let sign: T = side.unit();
            Ok(TangentLocus::Line {
                line: geom::Line {
                    origin: foot1 + w.normalize() * (sign * r1),
                    dir: a1,
                },
                gap: gap.jointly(parallel),
            })
        }
    }
}

/// What a closed-form pair's cross-section is read from, kept until a
/// read escalates ([`Pending::section`]).
enum Pending<T: Real> {
    /// The plane×cylinder arm on its frame.
    PlaneCylinder {
        pc: PlaneCylinder<T>,
        frame: RuledFrame<T>,
        plane_first: bool,
    },
    /// The plane×elliptic cylinder arm.
    PlaneElliptic {
        touch: EllipticTouch<T>,
        plane_first: bool,
    },
    /// The parallel-cylinder arm at its feet.
    Cylinders {
        radii: (T, T),
        dirs: (Vec3<T>, Vec3<T>),
        lines: (geom::Line<T>, geom::Line<T>),
        axes: ParallelAxes<T>,
    },
}

impl<T: Decide> Pending<T> {
    /// The pair's arm at `reach`, either order; `None` for kinds outside
    /// the lane.
    fn of(a: &Surface<T>, b: &Surface<T>, reach: &Reach<T>) -> Option<Self> {
        let plane_cylinder = |plane: &geom::Frame<T>, cylinder: &geom::Frame<T>, r, plane_first| {
            let pc = PlaneCylinder {
                q: plane.origin(),
                n: plane.axis(),
                o: cylinder.origin(),
                a: cylinder.axis_unit(),
                r,
            };
            Self::PlaneCylinder {
                frame: reach.ruled_pivot_lever(&pc),
                pc,
                plane_first,
            }
        };
        let plane_elliptic = |plane: &Surface<T>, wall: &Surface<T>, plane_first| {
            let frame = plane
                .frame()
                .filter(|_| plane.kind() == geom::SurfaceKind::Plane)?;
            let (at, section) = crate::elliptic_wall::elliptic_section(wall)?;
            Some(Self::PlaneElliptic {
                touch: EllipticTouch::of((frame.origin(), frame.axis()), (&at, section), reach),
                plane_first,
            })
        };
        if let Some(pending) = plane_elliptic(a, b, true).or_else(|| plane_elliptic(b, a, false)) {
            return Some(pending);
        }
        match (a, b) {
            (Surface::Plane { frame: plane }, Surface::Cylinder { frame, radius }) => {
                Some(plane_cylinder(plane, frame, radius.size(), true))
            }
            (Surface::Cylinder { frame, radius }, Surface::Plane { frame: plane }) => {
                Some(plane_cylinder(plane, frame, radius.size(), false))
            }
            (
                Surface::Cylinder {
                    frame: one,
                    radius: r1,
                },
                Surface::Cylinder {
                    frame: two,
                    radius: r2,
                },
            ) => {
                let lines = (one.axis_line(), two.axis_line());
                Some(Self::Cylinders {
                    radii: (r1.get(), r2.get()),
                    dirs: (one.axis(), two.axis()),
                    lines,
                    axes: parallel_axes_at(reach, lines.0, lines.1),
                })
            }
            _ => None,
        }
    }

    /// The cross-section ([`Section`]), `None` where its direction does
    /// not decide.
    fn section(&self, reach: &Reach<T>, band: Band) -> Option<Section<T>> {
        match self {
            Self::PlaneCylinder {
                pc,
                frame,
                plane_first,
            } => Section::plane_cylinder(pc, frame, *plane_first, reach, band),
            Self::PlaneElliptic { touch, plane_first } => {
                let round =
                    Section::plane_cylinder(&touch.pc, &touch.frame, *plane_first, reach, band)?;
                let Walls::PlaneCylinder { h, r, .. } = round.walls else {
                    unreachable!("a plane and a cylinder's section")
                };
                let aside = round.across.get().dot(touch.crest);
                Some(Section {
                    at: touch.on_the_wall(),
                    across: round.across,
                    walls: Walls::PlaneElliptic {
                        plane_first: *plane_first,
                        h,
                        support: r,
                        run: aside.abs() + touch.along,
                    },
                })
            }
            Self::Cylinders {
                radii, dirs, axes, ..
            } => Section::cylinders(*radii, *dirs, axes, reach, band),
        }
    }
}

/// **A closed-form pair's cross-section across its locus**, where a
/// face that does not reach the locus is read against the other
/// carrier. `across` is the unit direction perpendicular to the locus
/// in the plane both carriers are tangent to, and `at` a point as far
/// along `across` as the locus, which a face's extent is read from.
///
/// Each carrier is a line (a plane) or a circle (a cylinder) in every
/// section perpendicular to the first cylinder's axis, the plane's
/// axis in the plane×cylinder arm; `slack` bounds how far the second
/// carrier stands, across the reach, from its section at the feet (the
/// tilt the axis row allows, levered across the reach). A point of a
/// face that stands `s` or more off `at` along `across` is
/// then at least [`Section::clearance`] off the other carrier, so a
/// face whose padded extent stands there lies definitely clear of the
/// other face.
struct Section<T: Real> {
    across: UnitVec3<T>,
    at: Point3<T>,
    walls: Walls<T>,
}

/// The two carriers in the section, in the pair's order.
enum Walls<T: Real> {
    /// A plane and a cylinder of radius `r` whose axis stands at least
    /// `h` off the plane across the reach; `plane_first` where the
    /// plane is the pair's first.
    PlaneCylinder { plane_first: bool, h: T, r: T },
    /// As [`Self::PlaneCylinder`], the wall an ellipse whose support along
    /// the plane's normal is `support`. A wall point at the angle `φ` round
    /// from the one the plane touches stands `support·cos φ` along the
    /// normal, and at most `run·|sin φ|` across from it where `cos φ ≥ 0`.
    PlaneElliptic {
        plane_first: bool,
        h: T,
        support: T,
        run: T,
    },
    /// Two cylinders of radii `radii` whose axes stand `d` apart at the
    /// feet, the second within `slack` of its section there.
    Cylinders { radii: (T, T), d: T, slack: T },
}

impl<T: Decide> Section<T> {
    /// The plane×cylinder section on `frame`: `across` is the axis
    /// crossed with the normal, which the plane holds and which is
    /// perpendicular to the axis, and the plane's height off the axis
    /// moves by the axis' normal component times the farthest the
    /// reach stands from the foot. `None` where `across` does not
    /// decide a direction.
    fn plane_cylinder(
        pc: &PlaneCylinder<T>,
        frame: &RuledFrame<T>,
        plane_first: bool,
        reach: &Reach<T>,
        band: Band,
    ) -> Option<Self> {
        // `r·|a × n|`: the wall's reach across the locus, a length.
        let across =
            UnitVec3::new(pc.a.get().cross(pc.n) * pc.r.get(), LocusRead::Across, band).ok()?;
        let tilt = frame.c.abs() * reach.lever_from(frame.o).length();
        Some(Self {
            at: frame.o,
            across,
            walls: Walls::PlaneCylinder {
                plane_first,
                h: frame.gap_signed.abs() - tilt,
                r: pc.r.get(),
            },
        })
    }

    /// The parallel-cylinder section at the feet (`axes`): `across` is
    /// the first axis crossed with the offset between the feet, and the
    /// second axis, read in the first's direction through its foot,
    /// moves by the two directions' difference times the farthest the
    /// reach stands from that foot. `None` where `across` does not
    /// decide a direction (the axes in band of coaxial).
    fn cylinders(
        radii: (T, T),
        (a1, a2): (Vec3<T>, Vec3<T>),
        axes: &ParallelAxes<T>,
        reach: &Reach<T>,
        band: Band,
    ) -> Option<Self> {
        // `|a1 × d_vec| = |d_vec|`, the axes' offset, a length.
        let across = UnitVec3::new(a1.cross(axes.d_vec), LocusRead::Across, band).ok()?;
        let foot2 = axes.foot1 + axes.d_vec;
        let turn = (a1 - a2).norm().min((a1 + a2).norm());
        Some(Self {
            at: axes.foot1,
            across,
            walls: Walls::Cylinders {
                radii,
                d: axes.d_vec.norm(),
                slack: turn * reach.lever_from(foot2).length(),
            },
        })
    }

    /// The least distance from a point of face `i`'s carrier that
    /// stands `s` or more off the locus across it to the other carrier.
    /// A point of a wall of radius `ri` at angle `φ` from the locus
    /// stands `ri·|sin φ|` across, so `|cos φ| ≤ k`; its distance to
    /// the other circle's centre, `D` from its own, then lies between
    /// `√(ri² + D² ∓ 2·ri·D·k)`.
    fn clearance(&self, i: usize, s: T) -> T {
        let zero = T::zero();
        let s = s.max(zero);
        let room = |s: T, r: T| (T::one() - (s / r).powi(2)).max(zero).sqrt();
        match self.walls {
            Walls::PlaneCylinder { plane_first, h, r } => {
                if (i == 0) == plane_first {
                    // A plane point `s` across stands `√(s² + h²)` or
                    // more off the axis.
                    (s.powi(2) + h.max(zero).powi(2)).sqrt() - r
                } else {
                    h - r * room(s, r)
                }
            }
            Walls::PlaneElliptic {
                plane_first,
                h,
                support,
                run,
            } => {
                let over = |s: T| h - support * room(s, run);
                if (i == 0) == plane_first {
                    // A wall point within half of `s` of the locus stands
                    // the other half off a plane point `s` across; one
                    // farther off is as low as the arm below says.
                    let half = s / T::from_f64(2.0);
                    half.min(over(half))
                } else {
                    over(s)
                }
            }
            Walls::Cylinders { radii, d, slack } => {
                let (ri, rj) = if i == 0 { radii } else { (radii.1, radii.0) };
                let k = room((s - slack).max(zero), ri);
                let base = ri.powi(2) + d.powi(2);
                let cross = (ri + ri) * d * k;
                let near = (base - cross).max(zero).sqrt();
                let far = (base + cross).sqrt();
                (near - rj).max(rj - far) - slack
            }
        }
    }

    /// Whether some face's extent across the locus (`extents`, read
    /// from `at` along `across`) stands far enough off it to lie definitely clear
    /// of the other carrier, decided on `LocusRead::FaceClear`: the
    /// first clearance decided positive, `None` where none is.
    fn faces_clear(
        &self,
        extents: impl FnOnce(Point3<T>, UnitVec3<T>) -> [Option<(T, T)>; 2],
        band: Band,
    ) -> Option<Decided> {
        extents(self.at, self.across)
            .into_iter()
            .enumerate()
            .find_map(|(i, extent)| {
                let (lo, hi) = extent?;
                let s = lo.max(T::zero() - hi);
                decide_reported(LocusRead::FaceClear, Margin::of(self.clearance(i, s)), band)
                    .ok()
                    .filter(|decided| decided.sign == Sign::Positive)
            })
    }
}

/// **Definite counter-evidence answers before an in-band parallelism.**
/// Each closed-form tangency needs its axis row Zero AND its gap row
/// Zero, so where the axis row is in band (`diag`, its run `axis`)
/// and the gap row, read across the reach with the tilt beside it,
/// still decides a crossing or a clearance (`refute`'s `(apart,
/// predicate, decided)`), the pair is definitely not tangent and the axis row's
/// escalation is superseded. Otherwise the escalation stands, and the
/// gap reading it rests on nothing is dropped.
#[expect(
    clippy::disallowed_methods,
    reason = "reader door, whole: a gap that refutes is spliced whole, and one that refutes nothing is dropped (ledger row F84)"
)]
fn definite_over_in_band<R>(
    diag: Indeterminate,
    axis: geom_core::k_stats::Sealed<R>,
    refute: impl FnOnce() -> Option<(bool, geom_core::Predicate, Decided)>,
) -> TangentLocusError {
    let refuted = geom_core::k_stats::sealed(refute);
    let refuted = if refuted.look().is_some() {
        let _ = axis.superseded();
        refuted.splice()
    } else {
        let _ = axis.splice();
        refuted.dropped_under("F84")
    };
    match refuted {
        Some((apart, predicate, decided)) => TangentLocusError::NotTangent {
            apart,
            predicate,
            decided,
        },
        None => TangentLocusError::undecided(diag),
    }
}

/// What a parallel cylinder pair's gap rows read.
enum CylinderGap {
    /// `r1 + r2 − d` Zero: external tangency, with its margin.
    External(MarginDiag),
    /// `|r1 − r2| − d` Zero: internal tangency, with its margin.
    Internal(MarginDiag),
    /// A definite clearance or crossing, with the row that decided it
    /// and its reading.
    NotTangent {
        apart: bool,
        predicate: geom_core::Predicate,
        decided: Decided,
    },
}

/// **The gap rows of two cylinders whose axes stand `d` apart**, each
/// read across the reach with the axes' `swing` beside it: external
/// tangency first (`|w| = r1 + r2`, the common case and the flush
/// detector's), internal (`|w| = |r1 − r2|`) second. Fixed probe order
/// (D9).
fn parallel_cylinder_gaps<T: Decide>(
    radii: (T, T),
    d: T,
    swing: T,
    band: Band,
) -> Result<CylinderGap, Indeterminate> {
    match parallel_cylinder_gap_reported(radii, d, swing, band)? {
        (Sign::Zero, gap) => return Ok(CylinderGap::External(gap)),
        (Sign::Negative, margin) => {
            return Ok(CylinderGap::NotTangent {
                apart: true,
                predicate: CcDecision::ParallelGap.erased(),
                decided: Decided {
                    sign: Sign::Negative,
                    margin,
                    predicate: CcDecision::ParallelGap.erased(),
                },
            });
        }
        (Sign::Positive, _) => {}
    }
    let internal = LocusRead::InternalGap.erased();
    Ok(
        match decide_across_reported(
            [LocusRead::InternalGap, LocusRead::InternalGapFloor],
            (radii.0 - radii.1).abs() - d,
            swing,
            band,
        )
        .map_err(geom_core::Escalation::erased)?
        {
            (Sign::Zero, gap) => CylinderGap::Internal(gap),
            // d < |r1 − r2|: one cylinder nested strictly inside the
            // other, their least distance definitely positive.
            (sign @ Sign::Positive, margin) => CylinderGap::NotTangent {
                apart: true,
                predicate: internal,
                decided: Decided {
                    sign,
                    margin,
                    predicate: internal,
                },
            },
            // |r1 − r2| < d < r1 + r2: the surfaces cross.
            (sign @ Sign::Negative, margin) => CylinderGap::NotTangent {
                apart: false,
                predicate: internal,
                decided: Decided {
                    sign,
                    margin,
                    predicate: internal,
                },
            },
        },
    )
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use geom_core::Tol;

    /// **Two parallel cylinders' gap read across their axes' swing
    /// offers a tolerance that decides it.** Radii `1` and `0.5`, axes
    /// `6e-9` past touching, a swing of `2e-9`, in a band of `1e-9`:
    /// the far row, `8e-9`, is in band. The tolerance its refusal
    /// offers, off the floor `4e-9`, reads the pair apart; the one the
    /// far reading alone would offer, `8e-10`, refuses again on the
    /// floor.
    #[test]
    fn a_parallel_gap_across_a_swing_offers_a_tolerance_that_decides_it() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let gaps = |band: Band| parallel_cylinder_gaps((1.0, 0.5), 1.5 + 6e-9, 2e-9, band);
        let refused = gaps(band).err().expect("the far row in band");
        assert_eq!(refused.predicate, CcDecision::ParallelGap.erased());
        let offered = refused.offered_band().expect("a floor with a size");
        assert!(
            matches!(
                gaps(offered),
                Ok(CylinderGap::NotTangent { apart: true, .. })
            ),
            "at the offered band: {:?}",
            gaps(offered).err()
        );
        let far_offer = Band::new(8e-10, 8e-9).unwrap();
        assert_eq!(
            gaps(far_offer).err().map(|e| e.predicate),
            Some(CcDecision::ParallelGapFloor.erased()),
            "at the far reading's own offer"
        );
    }

    /// **The kinds the lane holds are the kinds its dispatch reads.** A
    /// pair [`tangent_locus_kinds`] places off the closed form is
    /// `Unsupported`, and a pair on it is not. Red when either side moves
    /// alone.
    #[test]
    fn the_lane_kinds_are_the_dispatchs() {
        let band = Band::linear(Tol::witness()).unwrap();
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, -1.0), Vec3::unit_z(), Vec3::unit_x()),
        };
        let cyl = Surface::Cylinder {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_x(), Vec3::unit_z()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let beside = Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 2.0), Vec3::unit_x(), Vec3::unit_z()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let oval = Surface::EllipticCylinder {
            frame: geom::Frame::new(Point3::new(0.0, 0.0, 2.0), Vec3::unit_x(), Vec3::unit_z()),
            section: geom::SectionAxes::fixture(1.0, 0.5, geom_core::Tol::witness()),
        };
        let metre = ExtentBall::fixture(Point3::origin(), 1.0);
        for (a, b) in [
            (&plane, &cyl),
            (&cyl, &plane),
            (&cyl, &beside),
            (&plane, &oval),
            (&oval, &plane),
            (&oval, &cyl),
            (&cyl, &oval),
            (&sphere, &oval),
            (&plane, &plane),
            (&plane, &sphere),
            (&sphere, &cyl),
        ] {
            let unsupported = matches!(
                tangent_locus(a, b, metre, band),
                Err(TangentLocusError::Unsupported { .. })
            );
            assert_eq!(
                tangent_locus_kinds(a.kind(), b.kind()) == LocusKinds::ClosedForm,
                !unsupported,
                "{:?} x {:?}",
                a.kind(),
                b.kind()
            );
        }
    }

    /// **The axis row is levered over the consumed extent.** A unit
    /// cylinder resting on `z = 0` at the origin, its axis rising
    /// `0.3·ε` per metre along `x`: over a 1 m patch about the origin
    /// (a 2 m lever from the axis) the tilt reads zero and the ruling
    /// is minted; over a 10 m patch along `x` the lever is 6 m, the tilt
    /// reads in band, and the row escalates rather than mint a ruling
    /// the far end stands `3·ε` off.
    #[test]
    fn the_axis_row_reads_the_tilt_across_the_extent() {
        let band = Band::linear(Tol::witness()).unwrap();
        let theta: f64 = 0.3 * band.zero();
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let cyl = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 1.0),
                Vec3::new(theta.cos(), 0.0, theta.sin()),
                Vec3::unit_z(),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let metre = ExtentBall::fixture(Point3::origin(), 1.0);
        match tangent_locus(&plane, &cyl, metre, band) {
            Ok(TangentLocus::Line { .. }) => {}
            other => panic!("over a metre the tilt reads zero and the ruling is minted: {other:?}"),
        }
        let ten = ExtentBall::fixture(Point3::new(5.0, 0.0, 0.0), 5.0);
        match tangent_locus(&plane, &cyl, ten, band) {
            Err(TangentLocusError::Escalated(d)) => assert_eq!(
                d.predicate,
                SectionPoseRead::PlaneCylinderParallel.erased(),
                "the axis row escalates"
            ),
            other => panic!("over 10 m the tilt reads in band and escalates: {other:?}"),
        }
    }

    fn x_cylinder(y: f64, z: f64, radius: f64) -> Surface<f64> {
        Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, y, z), Vec3::unit_x(), Vec3::unit_z()),
            radius: geom::Radius::fixture(radius, geom_core::Tol::witness()),
        }
    }

    /// **A plane through a cylinder's axis, the axis in band of it,
    /// crosses.** A unit cylinder along `x` whose axis stands
    /// `√(zero·escalate)` above `z = 0`: the plane cuts it along two
    /// rulings a metre from the axis, whichever side the axis lies on,
    /// so the section's `SectionPoseRead::PlaneCylinderGap` decides the crossing. The
    /// side of the axis is not a question the tangency asks.
    #[test]
    fn an_axis_in_band_of_the_plane_crosses_rather_than_escalates() {
        let band = Band::linear(Tol::witness()).unwrap();
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let cyl = x_cylinder(0.0, (band.zero() * band.escalate()).sqrt(), 1.0);
        let metre = ExtentBall::fixture(Point3::origin(), 1.0);
        match tangent_locus(&plane, &cyl, metre, band) {
            Err(TangentLocusError::NotTangent {
                apart: false,
                predicate,
                decided,
            }) if predicate == SectionPoseRead::PlaneCylinderGap.erased() => assert_eq!(
                decided.sign,
                Sign::Positive,
                "the gap under the radius keeps its reading: {decided:?}"
            ),
            other => panic!("the plane definitely cuts the cylinder: {other:?}"),
        }
    }

    /// **On exactly parallel axes the external gap reads both radii, in
    /// either order.** Radii `1` and `1 − 0.9·zero` (equal within the
    /// band, so the declaration verifies), axes `r1 + r2 − 0.6·zero`
    /// apart: the walls overlap by `0.6·zero`, inside the zero band. The
    /// gap is `r1 + r2 − d` whichever cylinder comes first; one radius
    /// doubled would put `1.5·zero` on one order (in band, escalating)
    /// and `−0.3·zero` on the other (tangent). The axes are parallel
    /// exactly, so no tilt pivot enters the reading.
    #[test]
    fn on_exact_parallels_the_external_gap_reads_both_radii_in_either_order() {
        use crate::intersect::{EqualCylinderSection, cylinder_cylinder_section};
        let band = Band::linear(Tol::witness()).unwrap();
        let zero = band.zero();
        let (r1, r2) = (1.0, 1.0 - 0.9 * zero);
        let c1 = x_cylinder(0.0, 0.0, r1);
        let c2 = x_cylinder(r1 + r2 - 0.6 * zero, 0.0, r2);
        let metre = ExtentBall::fixture(Point3::origin(), 1.0);
        for (label, a, b) in [("c1, c2", &c1, &c2), ("c2, c1", &c2, &c1)] {
            match tangent_locus(a, b, metre, band) {
                Ok(TangentLocus::Line { .. }) => {}
                other => panic!("{label}: the witness mints the ruling: {other:?}"),
            }
            match cylinder_cylinder_section(a, b, &metre, band) {
                Ok(EqualCylinderSection::TangentLine(_)) => {}
                other => panic!("{label}: the section classifies the same tangency: {other:?}"),
            }
        }
    }

    /// A unit cylinder whose axis stands at height 1 above `z = 0` at
    /// `x = 0`, rising `0.3·zero` per metre along `x`, its stored origin
    /// `back` metres behind that point along the axis.
    fn tilted_resting_cylinder(back: f64, zero: f64) -> Surface<f64> {
        let theta = 0.3 * zero;
        let axis = Vec3::new(theta.cos(), 0.0, theta.sin());
        Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 1.0) - axis * back,
                axis,
                Vec3::unit_y(),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        }
    }

    /// **The gap is read where the extent is, not at the stored
    /// origin.** The resting, barely tilted cylinder of
    /// [`tilted_resting_cylinder`] stored 1000 m back along its axis:
    /// over a metre about the origin the tilt reads zero and the axis
    /// stands one radius off the plane, so the ruling mints. Read at the
    /// stored origin the axis would stand `300·zero` lower, a definite
    /// crossing.
    #[test]
    fn a_far_stored_origin_does_not_move_the_gap() {
        let band = Band::linear(Tol::witness()).unwrap();
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let cyl = tilted_resting_cylinder(1000.0, band.zero());
        let metre = ExtentBall::fixture(Point3::origin(), 1.0);
        match tangent_locus(&plane, &cyl, metre, band) {
            Ok(TangentLocus::Line {
                line: geom::Line { origin, .. },
                ..
            }) => assert!(
                origin.x.abs() < 1.0 && origin.z.abs() < band.zero(),
                "the ruling is read beside the extent, on the plane: {origin:?}"
            ),
            other => panic!("the resting cylinder is tangent across the extent: {other:?}"),
        }
    }

    /// **The tilt is levered from the foot to the far side of the
    /// extent, not over its radius alone.** The same cylinder stored at
    /// its foot, with a 1 m extent centred 5 m off its axis along `y`:
    /// the extent reaches `√26 + 1 ≈ 6.1` m from the foot, so the
    /// `0.3·zero` tilt reads `1.83·zero`, in band. Over the extent's
    /// radius alone it would read `0.3·zero` and mint a ruling that
    /// stands nearly twice the zero band off across the faces.
    #[test]
    fn the_tilt_is_levered_from_the_foot_across_the_extent() {
        let band = Band::linear(Tol::witness()).unwrap();
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let cyl = tilted_resting_cylinder(0.0, band.zero());
        let off_axis = ExtentBall::fixture(Point3::new(0.0, 5.0, 0.0), 1.0);
        match tangent_locus(&plane, &cyl, off_axis, band) {
            Err(TangentLocusError::Escalated(d)) => assert_eq!(
                d.predicate,
                SectionPoseRead::PlaneCylinderParallel.erased(),
                "the axis row escalates"
            ),
            other => panic!("the tilt levered across the extent reads in band: {other:?}"),
        }
    }

    /// **A definite gap answers before an in-band tilt.** The plane
    /// pair above over the 10 m patch, its axis tilt in band, with the
    /// axis lowered or raised half a metre: no tilt in band closes a
    /// half-metre crossing or clearance, so the pair is definitely not
    /// tangent, on the gap row. At the tangent height the gap reads
    /// zero and the axis row's escalation stands.
    #[test]
    fn a_definite_gap_refuses_a_plane_pair_whose_tilt_is_in_band() {
        let band = Band::linear(Tol::witness()).unwrap();
        let theta: f64 = 0.3 * band.zero();
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let cyl = |height: f64| Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, height),
                Vec3::new(theta.cos(), 0.0, theta.sin()),
                Vec3::unit_z(),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let ten = ExtentBall::fixture(Point3::new(5.0, 0.0, 0.0), 5.0);
        for (height, want_apart, why) in [(0.5, false, "crossing"), (1.5, true, "clear")] {
            match tangent_locus(&plane, &cyl(height), ten, band) {
                Err(TangentLocusError::NotTangent {
                    apart,
                    predicate,
                    decided,
                }) => {
                    assert_eq!(apart, want_apart, "{why}");
                    assert_eq!(
                        predicate,
                        SectionPoseRead::PlaneCylinderGap.erased(),
                        "{why}"
                    );
                    assert_eq!(
                        decided.sign == Sign::Negative,
                        want_apart,
                        "{why}: the gap's reading is the verdict's: {decided:?}"
                    );
                    assert!(!decided.margin.is_invalid(), "{why}: {decided:?}");
                }
                other => panic!("{why}: the gap refutes the tangency: {other:?}"),
            }
        }
        match tangent_locus(&plane, &cyl(1.0), ten, band) {
            Err(TangentLocusError::Escalated(d)) => {
                assert_eq!(d.predicate, SectionPoseRead::PlaneCylinderParallel.erased());
            }
            other => panic!("at the tangent height the tilt escalates: {other:?}"),
        }
    }

    /// The same for two cylinders: unit cylinders along `x` over the
    /// 10 m patch, the second's axis tilted in band, their axes 3 m
    /// apart (clear of each other) or 1 m apart (crossing). At 2 m the
    /// external gap reads zero and the axis row's escalation stands.
    #[test]
    fn a_definite_gap_refuses_a_cylinder_pair_whose_tilt_is_in_band() {
        let band = Band::linear(Tol::witness()).unwrap();
        let theta: f64 = 0.3 * band.zero();
        let along = |y: f64, tilt: f64| Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, y, 0.0),
                Vec3::new(tilt.cos(), 0.0, tilt.sin()),
                Vec3::unit_z(),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let ten = ExtentBall::fixture(Point3::new(5.0, 0.0, 0.0), 5.0);
        for (y, want, why) in [
            (3.0, (true, CcDecision::ParallelGap.erased()), "clear"),
            (1.0, (false, LocusRead::InternalGap.erased()), "crossing"),
        ] {
            match tangent_locus(&along(0.0, 0.0), &along(y, theta), ten, band) {
                Err(TangentLocusError::NotTangent {
                    apart,
                    predicate,
                    decided,
                }) => {
                    assert_eq!((apart, predicate), want, "{why}");
                    assert_ne!(decided.sign, Sign::Zero, "{why}: {decided:?}");
                    assert!(!decided.margin.is_invalid(), "{why}: {decided:?}");
                }
                other => panic!("{why}: the gap refutes the tangency: {other:?}"),
            }
        }
        match tangent_locus(&along(0.0, 0.0), &along(2.0, theta), ten, band) {
            Err(TangentLocusError::Escalated(d)) => {
                assert_eq!(d.predicate, CcDecision::Parallel.erased());
            }
            other => panic!("at the tangent distance the tilt escalates: {other:?}"),
        }
    }

    /// **A face that does not reach the locus settles an in-band
    /// reading.** A unit cylinder along `x` over the plane `z = 0`, its
    /// axis `5.5·ε` above the tangent height, so the gap row is in band.
    /// The across direction is `±ŷ` and the ruling stands at `y = 0`. A
    /// plane face over `y ∈ [0.01, 0.5]` stands about `5·10⁻⁵` off the
    /// wall at its nearest edge: no tangency, on the face row. A face
    /// over `y ∈ [−0.25, 0.25]` reaches the ruling and the gap row's
    /// escalation stands; so does a pair whose extents do not read.
    #[test]
    fn a_face_clear_of_the_ruling_settles_an_in_band_gap() {
        let band = Band::linear(Tol::witness()).unwrap();
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let cyl = Surface::Cylinder {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 1.0 + 5.5 * band.zero()),
                Vec3::unit_x(),
                Vec3::unit_z(),
            ),
            radius: geom::Radius::fixture(1.0, geom_core::Tol::witness()),
        };
        let reach = ExtentBall::fixture(Point3::new(0.5, 0.0, 0.0), 1.5);
        let wall = (-1.0, 1.0);
        let across = |plane_face: (f64, f64)| {
            move |_, dir: UnitVec3<f64>| {
                // The across direction is ±ŷ; read each face's span on it.
                let flip = |(lo, hi): (f64, f64)| {
                    if dir.get().y > 0.0 {
                        (lo, hi)
                    } else {
                        (-hi, -lo)
                    }
                };
                [Some(flip(plane_face)), Some(flip(wall))]
            }
        };
        match tangent_locus_of_faces(&plane, &cyl, reach, band, across((0.01, 0.5))) {
            Err(TangentLocusError::NotTangent {
                apart,
                predicate,
                decided,
            }) => {
                assert!(apart, "clear");
                assert_eq!(predicate, LocusRead::FaceClear.erased());
                assert_eq!(decided.sign, Sign::Positive, "the clearance: {decided:?}");
            }
            other => panic!("the face off the ruling is no tangency: {other:?}"),
        }
        match tangent_locus_of_faces(&cyl, &plane, reach, band, |at, d| {
            let [p, w] = across((0.01, 0.5))(at, d);
            [w, p]
        }) {
            Err(TangentLocusError::NotTangent { predicate, .. }) => {
                assert_eq!(predicate, LocusRead::FaceClear.erased(), "either order");
            }
            other => panic!("the face off the ruling, cylinder first: {other:?}"),
        }
        for (why, read) in [
            (
                "over the ruling",
                tangent_locus_of_faces(&plane, &cyl, reach, band, across((-0.25, 0.25))),
            ),
            (
                "unread",
                tangent_locus_of_faces(&plane, &cyl, reach, band, |_, _| [None, None]),
            ),
        ] {
            match read {
                Err(TangentLocusError::Escalated(d)) => {
                    assert_eq!(
                        d.predicate,
                        SectionPoseRead::PlaneCylinderGap.erased(),
                        "{why}"
                    );
                }
                other => panic!("{why}: the gap row escalates: {other:?}"),
            }
        }
    }

    /// The same for parallel cylinders: unit cylinders along `x`, the
    /// second's axis at `y = 2 + 5.5·ε` (outside) or the second a rod of
    /// radius 0.2 at `y = 0.8 − 5.5·ε` (inside). Across is `±ẑ`, the
    /// ruling at `z = 0`; the second's face over `z ∈ [0.1, 0.2]`
    /// stands off it, and one over `z ∈ [−0.1, 0.1]` reaches it.
    #[test]
    fn a_cylinder_face_clear_of_the_ruling_settles_an_in_band_gap() {
        let band = Band::linear(Tol::witness()).unwrap();
        let g = 5.5 * band.zero();
        let along = |y: f64, r: f64| Surface::Cylinder {
            frame: geom::Frame::new(Point3::new(0.0, y, 0.0), Vec3::unit_x(), Vec3::unit_z()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let reach = ExtentBall::fixture(Point3::new(0.5, 1.0, 0.0), 2.0);
        let across = |second: (f64, f64)| {
            move |_, dir: UnitVec3<f64>| {
                let flip = |(lo, hi): (f64, f64)| {
                    if dir.get().z > 0.0 {
                        (lo, hi)
                    } else {
                        (-hi, -lo)
                    }
                };
                [Some(flip((-1.0, 1.0))), Some(flip(second))]
            }
        };
        for (other, gap_row, why) in [
            (
                along(2.0 + g, 1.0),
                CcDecision::ParallelGap.erased(),
                "outside",
            ),
            (
                along(0.8 - g, 0.2),
                LocusRead::InternalGap.erased(),
                "inside",
            ),
        ] {
            let first = along(0.0, 1.0);
            match tangent_locus_of_faces(&first, &other, reach, band, across((0.1, 0.2))) {
                Err(TangentLocusError::NotTangent {
                    apart,
                    predicate,
                    decided,
                }) => {
                    assert!(apart, "{why}");
                    assert_eq!(predicate, LocusRead::FaceClear.erased(), "{why}");
                    assert_eq!(decided.sign, Sign::Positive, "{why}: {decided:?}");
                }
                other => panic!("{why}: the face off the ruling is no tangency: {other:?}"),
            }
            match tangent_locus_of_faces(&first, &other, reach, band, across((-0.1, 0.1))) {
                Err(TangentLocusError::Escalated(d)) => {
                    assert_eq!(d.predicate, gap_row, "{why}");
                }
                other => panic!("{why}: over the ruling the gap row escalates: {other:?}"),
            }
        }
    }

    /// **The face-clear bound at the band's edge.** Each pair's gap
    /// row is in band (`5.5·ε`), and one face's extent across the locus
    /// starts `s` off it, where the true clearance is the gap plus the
    /// two walls' bend, `s²/2` per unit curvature summed. At an `s`
    /// whose clearance stands inside the band the escalation stands; at
    /// one a few band widths clear, the face is clear. A bound loose on
    /// the unsound side by as little as `s` reads the first clear.
    #[test]
    fn the_face_clear_bound_holds_at_the_band_edge() {
        let band = Band::linear(Tol::witness()).unwrap();
        let (eps, g) = (band.zero(), 5.5 * band.zero());
        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let along = |origin: Point3<f64>, r: f64| Surface::Cylinder {
            frame: geom::Frame::new(origin, Vec3::unit_x(), Vec3::unit_z()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let reach = ExtentBall::fixture(Point3::new(0.5, 1.0, 0.0), 2.0);
        // `across` is ±ŷ for the plane pair and ±ẑ for the cylinders;
        // `which` is the face whose extent starts `s` off the ruling, the
        // other spanning it.
        let read = |a: &Surface<f64>, b: &Surface<f64>, z_across: bool, which: usize, s: f64| {
            tangent_locus_of_faces(a, b, reach, band, move |_, dir: UnitVec3<f64>| {
                let positive = if z_across { dir.get().z } else { dir.get().y } > 0.0;
                let span = |(lo, hi): (f64, f64)| if positive { (lo, hi) } else { (-hi, -lo) };
                let mut out = [Some(span((-1.0, 1.0))), Some(span((-1.0, 1.0)))];
                out[which] = Some(span((s, 0.5)));
                out
            })
        };
        let lifted = along(Point3::new(0.0, 0.0, 1.0 + g), 1.0);
        let unit = along(Point3::origin(), 1.0);
        let outside = along(Point3::new(0.0, 2.0 + g, 0.0), 1.0);
        let inside = along(Point3::new(0.0, 0.8 - g, 0.0), 0.2);
        // (pair, across ẑ, face, curvature sum): the clearance at `s` is
        // `g + κ·s²/2`.
        let rows = [
            ("plane face", &plane, &lifted, false, 0, 1.0),
            ("wall face over a plane", &plane, &lifted, false, 1, 1.0),
            ("outside wall", &unit, &outside, true, 1, 2.0),
            ("inside rod", &unit, &inside, true, 1, 4.0),
        ];
        for (why, a, b, z_across, which, kappa) in rows {
            let s_at = |clearance: f64| (2.0 * (clearance - g) / kappa).sqrt();
            match read(a, b, z_across, which, s_at(7.5 * eps)) {
                Err(TangentLocusError::Escalated(_)) => {}
                other => panic!("{why}: a face in band of the wall escalates: {other:?}"),
            }
            match read(a, b, z_across, which, s_at(25.5 * eps)) {
                Err(TangentLocusError::NotTangent { predicate, .. }) => {
                    assert_eq!(predicate, LocusRead::FaceClear.erased(), "{why}");
                }
                other => panic!("{why}: a face clear of the wall is no tangency: {other:?}"),
            }
        }
    }

    /// **An escalation the answer does not rest on stays off the log.**
    /// Near-coaxial cylinders (radii 1 and 0.5, axes `3·ε` apart) are
    /// definitely nested, so no cross-section is read; and where one
    /// face reads clear, the other face's in-band clearance is spliced
    /// superseded.
    #[test]
    fn a_definite_answer_leaves_no_escalation_on_the_log() {
        let band = Band::linear(Tol::witness()).unwrap();
        let reach = ExtentBall::fixture(Point3::new(0.5, 0.0, 0.0), 1.5);
        let along = |origin: Point3<f64>, r: f64| Surface::Cylinder {
            frame: geom::Frame::new(origin, Vec3::unit_x(), Vec3::unit_z()),
            radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
        };
        let bracket = geom_core::k_stats::Bracket::open();
        let out = tangent_locus(
            &along(Point3::origin(), 1.0),
            &along(Point3::new(0.0, 3.0 * band.zero(), 0.0), 0.5),
            reach,
            band,
        );
        let log = bracket.finish();
        assert!(
            matches!(out, Err(TangentLocusError::NotTangent { .. })),
            "{out:?}"
        );
        assert!(log.escalations.is_empty(), "nested: {:?}", log.escalations);

        let plane = Surface::Plane {
            frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        };
        let lifted = along(Point3::new(0.0, 0.0, 1.0 + 5.5 * band.zero()), 1.0);
        let flip = |dir: UnitVec3<f64>, (lo, hi): (f64, f64)| {
            if dir.get().y > 0.0 {
                (lo, hi)
            } else {
                (-hi, -lo)
            }
        };
        let bracket = geom_core::k_stats::Bracket::open();
        let out = tangent_locus_of_faces(&plane, &lifted, reach, band, |_, d| {
            [Some(flip(d, (1e-6, 0.5))), Some(flip(d, (0.5, 1.0)))]
        });
        let log = bracket.finish();
        assert!(
            matches!(out, Err(TangentLocusError::NotTangent { .. })),
            "{out:?}"
        );
        assert!(
            log.escalations.is_empty(),
            "one face clear: {:?}",
            log.escalations
        );
    }
}
