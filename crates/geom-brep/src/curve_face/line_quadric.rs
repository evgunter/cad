//! **The line × quadric door** ([`super::Door::LineRoots`]): the method
//! of a line against a cylinder's wall of either kind, a cone, a sphere or
//! a torus — the roots of the surface's residual along the line, once the
//! pose (`super::pose`) has decided the class: a wall's and a sphere's
//! quadratic roots, each read about the line's closest approach to the
//! quadric's axis or centre ([`Centred`]), the cone's, read about points
//! of the line beside the run ([`line_cone_quadratic`]), and the torus's
//! quartic ladder ([`line_torus_roots`]), whose formation is its own.
//!
//! Its older entries read the pose and then the method, deciding
//! nothing of their own: the sweep's `line_quadric_roots` (the door rows' reader), in the root
//! doors' shape ([`super::circle_roots::CircleRoots`]), refusing in its
//! own words ([`LineQuadricRefusal`], the arm that refused, which the
//! caller names a decision of its own), and the point-in-solid ray's
//! wall ([`line_wall_roots`]), sphere ([`line_sphere_roots`]) and cone
//! ([`line_cone_roots`]).

use super::circle_roots::{CircleRoots, DoorRefusal};
use crate::curve_pair::MeetFault;
use crate::quartic::{QuarticRoots, depressed_quartic_roots, quadratic_roots};
use crate::roots::{RootRefusal, Roots, Unsettled};
use geom_core::canonical_form::{FormTerm as _, Powers, Unweighted, centre_radii, torus_by_centre};
use geom_core::{Band, Decide, Indeterminate, Point3, Vec3};

geom_core::decisions! {
    /// What a line's crossings of a quadric or a torus read of their
    /// roots.
    pub enum LineQuadricRead {
        /// The quartic's discriminant.
        TorusDisc,
        /// The sign of the quartic's `p`.
        TorusShape,
        /// The sign of the quartic's `64s − 16p²`.
        TorusDepth,
        /// The quartic has an odd part.
        TorusOdd,
        /// A quadratic factor's discriminant.
        TorusSplit,
        /// The resolvent's largest root.
        TorusSplitLead,
    }
}

/// **Why `line_quadric_roots` (the door rows' reader) refused**: the arm, and what its finder
/// refused with. The wall, sphere and cone arms only escalate; the torus
/// arm reads [`RootRefusal`], whose fault is a kernel defect
/// ([`DoorRefusal::Invariant`]).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineQuadricRefusal {
    /// A wall's rung in band ([`line_wall_roots`]), with the rung.
    Wall(WallRootFault),
    /// The sphere's discriminant in band ([`line_sphere_roots`]).
    Sphere(Indeterminate),
    /// The torus's quartic ladder ([`line_torus_roots`]).
    Torus(DoorRefusal),
    /// A cone rung in band (the edge × cone quadratic over the run).
    Cone(Indeterminate),
}

impl LineQuadricRefusal {
    /// The refusal without its arm, for a reader that names no decision
    /// per arm, in any door's refusal shape.
    #[must_use]
    pub const fn door_refusal(self) -> DoorRefusal {
        match self {
            Self::Wall(WallRootFault { diag, .. }) | Self::Sphere(diag) | Self::Cone(diag) => {
                DoorRefusal::Escalated(diag)
            }
            Self::Torus(DoorRefusal::Escalated(diag)) => DoorRefusal::Escalated(diag),
            Self::Torus(DoorRefusal::Invariant(what)) => DoorRefusal::Invariant(what),
        }
    }
}

/// **The certified roots of the LINE against `surface`** over the run
/// `(t0, t1)` of the line's parameter, in the root doors' shape: the
/// door rows' reading, a test reader since the sweep reads [`super::cross()`]: the pose
/// ([`super::pose()`]), then the arm's method ([`line_method`]), mapped
/// back. The pose's `Lies` (a ruling of a wall, a generator of a cone) is
/// [`CircleRoots::On`]; a line parallel to a wall's axis off it, or any
/// other `Apart`, is [`CircleRoots::Miss`]; a graze is
/// [`Unsettled::Tangency`], its curvature in band too; a line through a
/// cone's apex is the apex's double root; an apex in band is
/// [`Unsettled::AtApex`]. `None` for a surface with no line root lane.
///
/// # Errors
///
/// [`LineQuadricRefusal`], the arm with the pose's or the method's
/// escalation.
#[cfg(test)]
pub fn line_quadric_roots<T: crate::ScalarLanes>(
    line: geom::Line<T>,
    (t0, t1): (T, T),
    surface: &geom::Surface<T>,
    band: Band,
) -> Result<Option<Result<CircleRoots<T>, Unsettled>>, LineQuadricRefusal> {
    use super::pose::{Pose, PoseRefusal, PoseRung};
    let arm = |diag: Indeterminate, rung: PoseRung| match *surface {
        geom::Surface::Cylinder { .. } => LineQuadricRefusal::Wall(WallRootFault {
            rung: if rung == PoseRung::AxisParallel {
                WallRung::AxisParallel
            } else {
                WallRung::Discriminant
            },
            diag,
        }),
        geom::Surface::Sphere { .. } => LineQuadricRefusal::Sphere(diag),
        geom::Surface::Torus { .. } => LineQuadricRefusal::Torus(DoorRefusal::Escalated(diag)),
        _ => LineQuadricRefusal::Cone(diag),
    };
    if !matches!(
        surface,
        geom::Surface::Cylinder { .. }
            | geom::Surface::Sphere { .. }
            | geom::Surface::Cone(_)
            | geom::Surface::Torus { .. }
    ) {
        return Ok(None);
    }
    let carrier = geom::Curve3::Line(line);
    let span = crate::curve_pair::Span::new(&carrier, (t0, t1));
    let pose = match super::pose::pose(&span, surface, band).map_err(|u| u.why) {
        Ok(pose) => pose,
        Err(refusal) if let Some(why) = refusal.unsettled() => return Ok(Some(Err(why))),
        // An apex spread the band cannot call is the apex's, refused
        // typed, never escalated.
        Err(
            PoseRefusal::InBand {
                rung: PoseRung::ApexSpread,
                ..
            }
            | PoseRefusal::Meter {
                rung: PoseRung::ApexSpread,
                ..
            },
        ) => return Ok(Some(Err(Unsettled::AtApex))),
        Err(PoseRefusal::InBand { rung, diag }) => return Err(arm(diag.reading(), rung)),
        Err(PoseRefusal::Meter { row, .. }) => return Ok(Some(Err(Unsettled::Meter { row }))),
        // The reader's kernel limit: nothing decides whether the span
        // lies on the surface.
        Err(PoseRefusal::KernelLimit(_)) => return Ok(Some(Err(Unsettled::KernelLimit))),
        // A kernel fault fails loud, never "not this door's".
        Err(PoseRefusal::Fault(what)) => {
            return Err(LineQuadricRefusal::Torus(DoorRefusal::Invariant(what)));
        }
        Err(PoseRefusal::Unbuilt(_)) => {
            return Ok(None);
        }
    };
    Ok(Some(match pose {
        Pose::Lies(_) => Ok(CircleRoots::On(crate::roots::OnCarrier)),
        Pose::Apart => Ok(CircleRoots::Miss),
        Pose::Tangent(_) => Err(Unsettled::Tangency),
        Pose::Through(apex) => Ok(Roots::<T, 2>::all([apex.at, apex.at]).widen()),
        Pose::Isolated(form) => {
            let read = line_method(line, (t0, t1), surface, form.0, band)
                .and_then(
                    |walked| match super::circle_roots::door_shape(&span, &walked, band) {
                        Ok(found) => Ok(Ok(found)),
                        Err(DoorRefusal::Escalated(diag)) => Ok(Err(diag)),
                        Err(DoorRefusal::Invariant(what)) => Err(what),
                    },
                )
                .map_err(|what| LineQuadricRefusal::Torus(DoorRefusal::Invariant(what)))?;
            match read {
                Ok(found) => found,
                Err(diag) => return Err(arm(diag, PoseRung::Discriminant)),
            }
        }
    }))
}

/// **The line arm's method**: the roots of an [`super::pose::Pose::Isolated`]
/// line, from what its pose computed. A wall's or a sphere's two roots
/// are the pose's own; a cone's are its quadratic's ([`cone_roots`], and
/// [`cone_root`] of a run that goes one way); a torus's are
/// [`line_torus_roots`]', whose refusals are the whole span's.
///
/// # Errors
///
/// A kernel fault's readings.
pub(super) fn line_method<T: Decide>(
    line: geom::Line<T>,
    (t0, t1): (T, T),
    surface: &geom::Surface<T>,
    form: super::pose::Formed<T>,
    band: Band,
) -> Result<super::cross::Walked<T>, &'static str> {
    use super::cross::Walked;
    use super::pose::{Formed, LineConeForm};
    match (form, surface.clone()) {
        (Formed::LineQuadratic { roots }, _) => Ok(Walked::closed(roots.to_vec())),
        (Formed::LineCone(form), geom::Surface::Cone(cone)) => {
            let slope = cone.slope();
            let cone = geom::Line {
                origin: cone.apex(),
                dir: cone.axis_unit(),
            };
            match form {
                LineConeForm::OneWay(across) => Ok(Walked::closed(vec![cone_root(
                    line,
                    (cone, slope),
                    (t0, t1),
                    across,
                )])),
                LineConeForm::Twice { disc } => Ok(Walked::closed(
                    cone_roots(line, (cone, slope), (t0, t1), disc).to_vec(),
                )),
                LineConeForm::Parallel => Ok(Walked::whole(
                    (t0, t1),
                    MeetFault::Unsettled(Unsettled::Degenerate),
                )),
            }
        }
        (
            Formed::LineTorus,
            geom::Surface::Torus {
                frame: torus_frame,
                ring,
                ..
            },
        ) => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            let (center, axis) = (torus_frame.origin(), torus_frame.axis_unit());
            let found = line_torus_roots(
                line,
                geom::Line {
                    origin: center,
                    dir: axis,
                },
                major_radius,
                minor_radius,
                band,
            );
            Walked::of_core((t0, t1), found.map(|f| -> CircleRoots<T> { f.widen() }))
        }
        _ => Err("the line arm's method was handed a form of another arm"),
    }
}

/// What [`line_wall_roots`] found. The three non-root answers are kept
/// APART rather than collapsed into one "no roots": each caller owes a
/// different thing to each of them — a ray retries a tangent and skips
/// a miss, an edge sweep refuses a tangent and clears a miss — and a
/// merged variant would let one caller silently inherit the other's
/// posture.
#[derive(Debug, Clone, Copy)]
pub enum WallRoots<T> {
    /// The line's drift off the axis over `span`, half of the window, is in the
    /// zero band, and the window is not shown clear of the wall: the residual is
    /// read as constant, so the quadratic degenerates and there is no root to
    /// report. How far the wall is stays the reader's to ask: `topo`'s ray lane
    /// passes the face only where the datum is more than `Kε` off it.
    AxisParallel,
    /// The discriminant is in the zero band — the line is TANGENT to
    /// the wall, and a tangency is not a crossing at any order this
    /// function can see.
    Tangent,
    /// No point of the window is on the wall: it is read more than `Kε` off, by
    /// the clearance or by a definitely negative discriminant. One reader needs
    /// that much, and not only more than `ε`: `topo`'s
    /// `solid_contain/curved_edges.rs` drops every edge of a missed face, and an
    /// edge may stand `ε` off its carrier.
    Miss,
    /// Two definite roots of the carrier's own parameter, in the window or
    /// past it, in [`Centred::roots`]' order: ascending, its `a` a square.
    Two([T; 2]),
}

/// The certified roots of the LINE `q + d·t` against the INFINITE
/// cylinder wall `(origin, axis, radius)` — the quadratic in metres
/// that the ray lane has solved since M5 PR 9, factored out so the
/// edge-sweep lane solves the same one.
///
/// **Roots, not hits.** Trimming to a face, ordering by advance and
/// counting them are the RAY's concerns and stay in
/// the ray's `cast_ray`; a line-edge span needs both roots, unordered by sign,
/// and folding them here would have made this the ray's function with
/// a second caller rather than a shared primitive.
///
/// **The window is `span` either side of the line's datum**, which is where a
/// ray's caller reads its crossings: a ray's line is stated from the middle of
/// what it is cast through, and starts before it.
///
/// **Asked first whether the window stands clear of the wall however the line
/// drifts** (`EdgeFacePose::Clearance`, [`super::pose::off_the_wall`]): a line
/// that does misses it, wherever past the window its roots may be, and the
/// record says that alone.
///
/// **Both trileans behind it are lengths.**
///
/// - **`EdgeFacePose::AxisParallel`**, the axis-parallel rung: `|d⊥|`,
///   the line's speed off the axis, levered by `span`, the run of the
///   line's own parameter over which the caller reads roots. Their
///   product is how far the line drifts off its distance from the axis
///   over that run. Zero ⇒ it drifts less than the band, so the residual
///   is constant there and no root lands in the run.
/// - **`EdgeFacePose::Disc`**: the discriminant over `|d⊥|²` is
///   the squared half-chord in the plane across the axis, `r² − p²` for
///   a line passing `p` from it, and over `2r` it is the depth the line
///   reaches inside the circle, the sphere arm's form
///   ([`line_sphere_roots`]). Positive ⇒ two definite roots; Zero ⇒
///   tangent; Negative ⇒ definite miss.
///
/// # Errors
///
/// [`WallRootFault`] — an in-band axis-parallel test or an in-band
/// discriminant, with the rung that escalated. The caller wraps it in
/// its own error type.
pub fn line_wall_roots<T: Decide>(
    line: geom::Line<T>,
    wall: geom::Line<T>,
    radius: T,
    span: T,
    band: Band,
) -> Result<WallRoots<T>, WallRootFault> {
    // The window that the roots are read in, `span` either side of the datum.
    let window = (T::zero() - span, span);
    let wall = (wall, radius);
    wall_roots(super::pose::off_the_wall(line, wall, window, band), || {
        super::pose::line_wall_read(line, wall, (T::zero(), span), window, band)
    })
}

/// **[`line_wall_roots`] on an elliptic cylinder's wall**: the same rungs
/// on the same margins, the section's support across the line for the
/// radius (the elliptic wall's pose, `curve_face`'s own reading).
///
/// # Errors
///
/// As [`line_wall_roots`].
pub fn line_elliptic_roots<T: Decide>(
    line: geom::Line<T>,
    wall: (&geom::Frame<T>, geom::SectionAxes<T>),
    span: T,
    band: Band,
) -> Result<WallRoots<T>, WallRootFault> {
    let window = (T::zero() - span, span);
    wall_roots(
        super::pose::off_the_elliptic_wall(line, wall, window, band),
        || super::pose::line_elliptic_read(line, wall, (T::zero(), span), window, band),
    )
}

/// A wall pose's roots past its `clearance`, or the rung that escalated.
fn wall_roots<T: Decide>(
    clearance: geom_core::k_stats::OneSided,
    read: impl FnOnce() -> Result<super::pose::LineQuadric<T>, Indeterminate>,
) -> Result<WallRoots<T>, WallRootFault> {
    use super::pose::{Answers, LineQuadric};
    let read = || match read() {
        Ok(LineQuadric::Parallel { .. }) => Ok(WallRoots::AxisParallel),
        Ok(LineQuadric::Apart) => Ok(WallRoots::Miss),
        Ok(LineQuadric::Graze { .. }) => Ok(WallRoots::Tangent),
        Ok(LineQuadric::Two(roots)) => Ok(WallRoots::Two(roots)),
        Ok(LineQuadric::Undecided { diag, .. }) => Err(WallRootFault {
            rung: WallRung::Discriminant,
            diag,
        }),
        Err(diag) => Err(WallRootFault {
            rung: WallRung::AxisParallel,
            diag,
        }),
    };
    super::pose::past_a_clearance(
        clearance,
        || Ok(WallRoots::Miss),
        read,
        // A root in the window refutes the clearance by its own bound, which is
        // then decided not clear: at the root the window is on the wall.
        |read| match *read {
            Ok(WallRoots::Miss) => Answers::Shown,
            _ => Answers::Unsaid,
        },
    )
}

/// **The line × wall quadratic** `|d⊥|²s² + 2(w⊥·d⊥)s + (|w⊥|² − r²)`,
/// read from the line's datum, its closest approach to the axis clamped
/// to the run `(t0, t1)` ([`Moved`], [`Centred`]).
pub(super) fn wall_quadratic<T: Decide>(
    line: geom::Line<T>,
    (wall, radius): (geom::Line<T>, T),
    run: (T, T),
) -> Centred<T> {
    let moved = wall_moved(line, wall, run);
    Centred {
        shift: moved.shift,
        coeffs: [
            moved.d.norm_squared(),
            moved.slope,
            moved.square - radius.powi(2),
        ],
    }
}

/// **The line × elliptic wall quadratic and its support**: the wall's
/// quadric form along the line times `h²`, read from the line's deepest
/// point clamped to `run` ([`Moved`], [`Centred`]), and `h`, the distance
/// from the axis of the section's tangent parallel to the line,
/// `√(dx²/a² + dy²/b²)·ab/|(dx, dy)|` for the line's components `(dx, dy)`
/// across the axis. On a circular section `h` is the radius and the
/// quadratic [`wall_quadratic`]'s.
pub(super) fn elliptic_quadratic<T: Decide>(
    line: geom::Line<T>,
    (frame, section): (&geom::Frame<T>, geom::SectionAxes<T>),
    run: (T, T),
) -> (Centred<T>, T) {
    let (a, b) = (section.semi_u(), section.semi_v());
    let round = |v: Vec3<T>, h: T| {
        let (x, y) = section.unit_of(frame, v);
        Vec3::new(x * h, y * h, T::zero())
    };
    let d = line.dir.get();
    let across = (d.dot(frame.u_ref()).powi(2) + d.dot(frame.v_ref()).powi(2)).sqrt();
    let support = round(d, T::one()).norm() * a * b / across;
    let moved = Moved::nearest(
        round(line.origin - frame.origin(), support),
        round(d, support),
        Some(super::ascending(run)),
    );
    (
        Centred {
            shift: moved.shift,
            coeffs: [
                moved.d.norm_squared(),
                moved.slope,
                moved.square - support.powi(2),
            ],
        },
        support,
    )
}

/// The line's offset from the wall's axis, across it, moved to its
/// nearest approach held to `run`.
fn wall_moved<T: Decide>(line: geom::Line<T>, wall: geom::Line<T>, run: (T, T)) -> Moved<T> {
    let geom::Line { origin: q, dir: d } = line;
    let geom::Line { origin, dir: axis } = wall;
    let w0 = q - origin;
    let w0p = wall.offset(q);
    let dp = d.get() - axis.get() * d.get().dot(axis.get());
    // `w₀⊥` is `w₀`'s part across the axis, a difference that reads `w₀`
    // twice; `w₀⊥·d⊥ = w₀·d⊥` and `w₀⊥ × d⊥ = ((w₀ × d)·â)·â` read it once.
    Moved::nearest_read(w0p, dp, Some(super::ascending(run)), || {
        (w0.dot(dp), w0.cross(d.get()).dot(axis.get()).powi(2))
    })
}

/// **A line's nearest approach to a wall's axis or a sphere's centre over
/// a run of it** ([`wall_approach`], [`sphere_approach`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct Approach<T> {
    /// The parameter of the whole line's nearest approach, wherever the
    /// run stands. No finite number where the line is not read as turning
    /// from the axis (parallel to it), whose distance is then constant.
    pub free: T,
    /// The least distance of the run's points from the axis or the centre.
    pub least: T,
}

/// [`Approach`] of `line` to the axis `wall` over `run`.
pub(super) fn wall_approach<T: Decide>(
    line: geom::Line<T>,
    wall: geom::Line<T>,
    run: (T, T),
) -> Approach<T> {
    wall_moved(line, wall, run).approach()
}

/// [`Approach`] of `line` to the point `center` over `run`.
pub(super) fn sphere_approach<T: Decide>(
    line: geom::Line<T>,
    center: Point3<T>,
    run: (T, T),
) -> Approach<T> {
    let run = Some(super::ascending(run));
    Moved::nearest(line.origin - center, line.dir.get(), run).approach()
}

/// **An offset `w₀` moved along `d` by `shift`**, as a quadratic read
/// about the moved point needs it: `w·d`, `|w|²` and `w·v` for
/// `w = w₀ + d·shift`.
struct Moved<T: geom_core::Real> {
    w0: Vec3<T>,
    d: Vec3<T>,
    /// The closest approach's own parameter, before the clamp.
    free: T,
    shift: T,
    /// `w·d`.
    slope: T,
    /// `|w|²`.
    square: T,
}

impl<T: Decide> Moved<T> {
    /// **Moved to the closest approach to `w₀`'s origin, clamped to `run`**
    /// where there is one, `excess` being how far the clamp moves it along
    /// `d`: `w = w_free + d·excess`, with `w_free` the approach, square to
    /// `d`.
    ///
    /// Each of `w·d` and `|w|²` has two readings, met
    /// ([`geom_core::Real::meet_readings`], which says for what values):
    /// about a start far along its line the first alone is an order of
    /// magnitude wider. The first is the moved offset
    /// `w₀ + d·shift` read as it stands. The second is the clamped form:
    ///
    /// - `w·d = |d|²·excess`, spelled with `g = w₀·d` as
    ///   `min(|d|²·hi + g, 0) − min(−g − |d|²·lo, 0)`: zero wherever the
    ///   approach `−g/|d|²` is inside the run, the slope at the clamping
    ///   end elsewhere, read off `w₀` once in both, where `(w₀ + d·shift)·d`
    ///   reads it twice and, over a box, straddles zero.
    /// - `|w|² = (|w₀ × d|² + (w·d)²)/|d|²`, which reads `w₀` once where
    ///   the approach is inside the run and twice where the clamp binds,
    ///   where `|w₀ + d·shift|²` reads it once (the shift is the run's end
    ///   there) and twice inside the run.
    ///
    /// Per scalar:
    ///
    /// - `f64`: the first reading alone, the moved offset's own bits; the
    ///   clamped form is never built.
    /// - `Interval`: the intersection, no wider than either reading and
    ///   independent of their order.
    /// - `Dual<T>`: `T`'s meet on the value channel, with the first
    ///   reading's tangent.
    /// - `Sym<T>`: the value channel is `T`'s meet, the node the first
    ///   reading's, so at `Sym<f64>` the recorded form is the moved
    ///   offset's and at `Sym<Interval>` the value is the intersection.
    fn nearest(w0: Vec3<T>, d: Vec3<T>, run: Option<(T, T)>) -> Self {
        Self::nearest_read(w0, d, run, || (w0.dot(d), w0.cross(d).norm_squared()))
    }

    /// [`Self::nearest`] with `g = w₀·d` and `|w₀ × d|²` read by the
    /// caller's `clamped_inputs`, for an offset `w₀` that is itself a part
    /// of one read off the box once (a wall's offset across its axis).
    /// The shift is read off `w₀` itself, the spelling the moved offset's
    /// own reading takes. The clamped form, its inputs included, is built
    /// only inside the meet's second reading, so a scalar that does not
    /// meet never builds it.
    fn nearest_read(
        w0: Vec3<T>,
        d: Vec3<T>,
        run: Option<(T, T)>,
        clamped_inputs: impl Fn() -> (T, T),
    ) -> Self {
        let a2 = d.norm_squared();
        let free = (T::zero() - w0.dot(d)) / a2;
        let shift = match run {
            Some((lo, hi)) => free.max(lo).min(hi),
            None => free,
        };
        // `|d|²·excess`, read off `w₀` once.
        let clamped_slope = |g: T| match run {
            Some((lo, hi)) => {
                (a2 * hi + g).min(T::zero()) - (T::zero() - g - a2 * lo).min(T::zero())
            }
            None => T::zero(),
        };
        let moved = w0 + d * shift;
        let square = T::meet_readings(moved.norm_squared(), || {
            let (g, cross) = clamped_inputs();
            (cross + clamped_slope(g).powi(2)) / a2
        });
        let slope = T::meet_readings(moved.dot(d), || clamped_slope(clamped_inputs().0));
        Self {
            w0,
            d,
            free,
            shift,
            slope,
            square,
        }
    }

    /// The approach and its distance, `|w|²` met with a third reading:
    /// `|w_free|² + (w·d)²/|d|²`, `w_free` read at the free approach. A run
    /// enclosed widely about the approach widens only the second term, and
    /// that to second order.
    fn approach(&self) -> Approach<T> {
        let square = T::meet_readings(self.square, || {
            (self.w0 + self.d * self.free).norm_squared()
                + self.slope.powi(2) / self.d.norm_squared()
        });
        Approach {
            free: self.free,
            least: square.sqrt(),
        }
    }
}

/// **The line × sphere quadratic** `|d|²s² + 2(w·d)s + (|w|² − r²)`,
/// read from the line's datum, its closest approach to the centre
/// ([`Moved`], [`Centred`]): `w0` the line's origin from the centre and `d`
/// its direction, of any length.
pub(super) fn sphere_quadratic<T: Decide>((w0, d): (Vec3<T>, Vec3<T>), radius: T) -> Centred<T> {
    let moved = Moved::nearest(w0, d, None);
    Centred {
        shift: moved.shift,
        coeffs: [d.norm_squared(), moved.slope, moved.square - radius.powi(2)],
    }
}

/// **A line × quadric quadratic read from the line's datum**:
/// `a·s² + 2b·s + c` in `s = t − shift`, `shift` the line's closest
/// approach to the quadric's axis, centre or apex, clamped to the run
/// where the caller reads one. Its coefficients are read off the moved
/// offset `w₀ + d·shift` ([`Moved`]), `w₀` the line's point of statement
/// less the quadric's (across the axis, for a wall): a difference of the
/// line and the body, so the coordinates' size is in none of them, and
/// at the box scalars the moved offset's two readings are met, so a
/// start a box slides along the line moves the shift and not the
/// offset.
#[derive(Clone, Copy, Debug)]
pub struct Centred<T> {
    /// The datum's parameter on the line.
    pub shift: T,
    /// `[a, b, c]`.
    pub coeffs: [T; 3],
}

impl<T: Decide> Centred<T> {
    /// `b² − a·c`.
    pub fn disc(&self) -> T {
        let [a, b, c] = self.coeffs;
        b.powi(2) - a * c
    }

    /// **Both roots in the line's own parameter**, for a `disc` decided
    /// definitely positive: first the one where the quadratic falls, then
    /// the one where it rises, so ascending where `a` is positive and
    /// descending where it is negative.
    pub fn roots(&self, disc: T) -> [T; 2] {
        let [a, b, c] = self.coeffs;
        quadratic_roots(a, b, c, disc).map(|r| r + self.shift)
    }
}

/// **Which rung of [`line_wall_roots`] escalated**: the two questions
/// the line × wall quadratic asks before it has roots. Both margins are
/// lengths ([`line_wall_roots`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[cfg_attr(feature = "test-support", derive(strum::EnumIter))]
pub enum WallRung {
    /// Whether the line runs parallel to the wall's axis
    /// (`EdgeFacePose::AxisParallel`, `|d⊥|` levered by the run the
    /// caller reads): a positive margin has roots to find, a zero one a
    /// residual constant over that run.
    AxisParallel,
    /// Whether the line crosses the wall, grazes it or misses it
    /// (`EdgeFacePose::Disc`, `disc/|d⊥|²` over `2r`).
    Discriminant,
}

/// An escalation of [`line_wall_roots`], with the rung that raised it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WallRootFault {
    /// The rung that could not decide.
    pub rung: WallRung,
    /// Its diagnostics.
    pub diag: Indeterminate,
}

/// **A place on a line's run** for its cone's quadratic to be read from: the
/// one that `at` stands for, held to the run, as one number. It is a choice that
/// no answer depends on, so over a box it is one number too, and a point of the
/// run at every member. Where `at` is no finite number the run's middle serves:
/// a line has no vertex `−B/A` to stand at where `A` is zero, or a box's holds
/// zero.
fn beside<T: Decide>(at: T, (lo, hi): (T, T)) -> T {
    let middle = geom_core::mid_param(lo, hi);
    at.middle()
        .or_else(|| middle.middle())
        .map_or(middle, |place| T::from_place(place).max(lo).min(hi))
}

/// **The place that `at` stands for, as one number**, over a box too, so that a
/// quadratic formed there has no width of the place's in it: a choice that no
/// answer depends on.
fn placed<T: Decide>(at: T) -> T {
    at.middle().map_or(at, T::from_place)
}

/// **The line × cone quadratic**: the cone's quadric form along the line
/// `q + d·t`, `cos²α·ρ² − sin²α·h² = A s² + 2B s + C` in `s = t − shift`, `ρ`
/// the distance from the axis and `h` the height from the apex along it. `A` is
/// in `d`'s units squared, `B` in metres times them, `C` in m². It is positive
/// outside the double cone and zero on it; which nappe a root lands on is the
/// caller's question.
///
/// **It is formed from a point of the line beside the run**, where the line's
/// offset across the axis is `o` and its height `h`:
///
/// - `A = |d⊥|²cos²α − (d·â)²sin²α`, zero exactly where the line runs parallel
///   to a generator. Both terms are small where the line and the generator lie
///   near the axis, so a narrow cone loses nothing to a `cos²α` near one.
/// - `B = (o·d⊥)cos²α − h(d·â)sin²α`.
/// - `C = |o|²cos²α − h²sin²α`, each term the square of a radius there: the
///   line's, and the cone's.
///
/// So the apex's distance enters through where the axis and the radius are at
/// that height, once, and is squared in no term that is not the cone's radius.
///
/// **The point is the vertex held to the run** ([`beside`]), found
/// from the run's middle. There `B` is nothing, so `disc/A` is `−C`, whatever
/// the size of `A`.
pub(super) fn line_cone_quadratic<T: Decide>(
    line: geom::Line<T>,
    cone: geom::Line<T>,
    slope: geom::ConeSlope<T>,
    (lo, hi): (T, T),
) -> Centred<T> {
    let middle = geom_core::mid_param(lo, hi);
    let [a, b, _] = cone_coefficients(line, cone, slope, middle);
    cone_quadratic_from(
        line,
        (cone, slope),
        placed(beside(middle - b / a, (lo, hi))),
    )
}

/// [`line_cone_quadratic`] read from the line's point at `shift`.
fn cone_quadratic_from<T: Decide>(
    line: geom::Line<T>,
    (cone, slope): (geom::Line<T>, geom::ConeSlope<T>),
    shift: T,
) -> Centred<T> {
    Centred {
        shift,
        coeffs: cone_coefficients(line, cone, slope, shift),
    }
}

/// The line × cone quadratic's `[A, B, C]` about the line's point at `t`
/// ([`line_cone_quadratic`]).
fn cone_coefficients<T: Decide>(
    line: geom::Line<T>,
    cone: geom::Line<T>,
    slope: geom::ConeSlope<T>,
    t: T,
) -> [T; 3] {
    let (d, axis) = (line.dir.get(), cone.dir.get());
    let (sin2, cos2) = slope.squares();
    let along = d.dot(axis);
    let across = d - axis * along;
    let w = (line.origin - cone.origin) + d * t;
    let height = w.dot(axis);
    let off = w - axis * height;
    [
        across.norm_squared() * cos2 - along.powi(2) * sin2,
        off.dot(across) * cos2 - height * along * sin2,
        off.norm_squared() * cos2 - height.powi(2) * sin2,
    ]
}

/// The certified roots of the LINE `q + d·t` against the sphere
/// `(center, radius)`: `|d|²t² + 2(w·d)t + (|w|² − r²) = 0`, `w = q − c`.
/// `d` need not be unit — a ray's is, and a `Line` carrier's is by a
/// convention nothing checks — so the roots are in `d`'s own parameter.
///
/// The discriminant is metered as a LENGTH: `disc/|d|²` is the squared
/// half-chord in metres, so `disc/(|d|²·2r)` is the D4 ¶1-honest
/// margin, the form [`line_wall_roots`] takes across the axis too.
///
/// A line is never parallel to a sphere in the sense a wall's ruling
/// is, so [`WallRoots::AxisParallel`] is never answered, and no line
/// lies on a sphere: two distinct roots certify the line is off it.
///
/// # Errors
///
/// [`geom_core::Indeterminate`] — an in-band discriminant decision the
/// band cannot call, or a zero-length `d` (no line at all). The caller
/// wraps it in its own error type.
pub fn line_sphere_roots<T: Decide>(
    line: geom::Line<T>,
    center: Point3<T>,
    radius: T,
    band: Band,
) -> Result<WallRoots<T>, geom_core::Indeterminate> {
    ball_roots((line.origin - center, line.dir.get()), radius, band)
}

/// **The certified roots of a line against the spheroid on `frame` of
/// `radii`**, as [`line_sphere_roots`] answers them, in the line's own
/// parameter: the roots of the line's image against the sphere
/// [`geom::ToSphere`] maps the spheroid onto, which is run at the line's
/// parameter.
///
/// The discriminant is the image's, as a length, and no more than the
/// body's: the line reaches as deep inside the spheroid as its image
/// reaches inside the sphere, or deeper, and stands as far outside, or
/// farther. So a crossing and a miss are each certified, and a line that
/// passes the spheroid near the band may read a touch or refuse.
///
/// # Errors
///
/// As [`line_sphere_roots`].
pub fn line_spheroid_roots<T: Decide>(
    line: geom::Line<T>,
    (frame, radii): (geom::Frame<T>, geom::SpheroidRadii<T>),
    band: Band,
) -> Result<WallRoots<T>, geom_core::Indeterminate> {
    let onto = geom::ToSphere::of(frame, radii);
    ball_roots(onto.line(line), onto.radius(), band)
}

/// The roots of a line against a sphere, stated from its centre
/// ([`sphere_quadratic`]).
fn ball_roots<T: Decide>(
    line: (Vec3<T>, Vec3<T>),
    radius: T,
    band: Band,
) -> Result<WallRoots<T>, geom_core::Indeterminate> {
    use super::pose::LineQuadric;
    match super::pose::line_sphere_read(line, radius, band) {
        LineQuadric::Apart => Ok(WallRoots::Miss),
        // The sphere's read decides no axis-parallel rung.
        LineQuadric::Parallel { .. } => {
            unreachable!("the line × sphere read answered the wall's axis-parallel rung")
        }
        LineQuadric::Graze { .. } => Ok(WallRoots::Tangent),
        LineQuadric::Two(roots) => Ok(WallRoots::Two(roots)),
        LineQuadric::Undecided { diag, .. } => Err(diag),
    }
}

/// The certified real roots of the LINE `q + d·t` (with `d` a UNIT
/// direction) against the torus `(center, axis, R, r)`.
///
/// # The quartic, and why its leading coefficient is not a posture
///
/// With `w = q − c + d·t`, `h = w·â` and `ρ² = |w|² − h²`, the torus is
/// the zero set of `F = (|w|² + R² − r²)² − 4R²ρ²`. Substituting the ray
/// and depressing by `t → y − b` (with `b = (q−c)·d`) gives the DEPRESSED
/// MONIC quartic `y⁴ + p y² + q̂ y + s` with, writing `u` for the
/// component of `q − c` perpendicular to `d`, `m = |u|²`, `n = u·â`,
/// `e = d·â` and `M = m + R² − r²`:
///
/// ```text
/// p = 2M − 4R²(1 − e²)      q̂ = 8R²·e·n      s = M² − 4R²(m − n²)
/// ```
///
/// **The ladder that solves it is [`depressed_quartic_roots`]**, whose
/// docs state its count, its band and its rungs; what is the RAY's is
/// stated here. A reader arriving from the cone arm will look for the
/// vanishing leading coefficient that arm makes a posture of, and there
/// is none to find: `d` is a unit direction, so the leading coefficient
/// is `|d|⁴` and the degree cannot drop. At `f64` that is exactly 1; at
/// the `Interval` scalar it is an enclosure of 1, a few ulps wide, since
/// `normalize` cannot round to a unit vector exactly — **bounded away
/// from zero either way**, which is all the monic form needs. The lever
/// is `ext = R + r`.
///
/// **The quartic is the count's alone.** Where the crossings stand is read on
/// the line's own distance to the torus (`super::torus_place`), and at an
/// enclosure each root is shown to hold its crossing. At `f64` the point of a
/// root is on the line and the torus to a rounding of its distance from the
/// torus's centre, and its place along the line is good to that over the sine
/// of the line to the torus there.
///
/// What the ray's symmetry alignments degrade is the root structure,
/// and they land on the ladder's rungs (rows `line_quadric_torus_*`):
///
/// * a ray along the axis (`e = ±1`, where `1 − e² = 0` and the `t²`
///   coefficient loses its `R²` term) and a ray in the midplane
///   (`n = 0`, `q̂ = 0`) each merge roots for the poses that touch the
///   tube: rung 1, `LineQuadricRead::TorusDisc` Zero. Uncertain count — graze,
///   retry.
/// * every axis-parallel ray (`n = 0`) and every midplane ray (`e = 0`)
///   has `q̂ = 8R²·e·n` zero, the biquadratic arm (rung 2,
///   `LineQuadricRead::TorusOdd`); the four-root ray through the hole is in it.
/// * a ray all but perpendicular to the axis has a resolvent root
///   `≈ q̂²/c1` that can fall in rung 3's band (`LineQuadricRead::TorusSplitLead`).
/// * an [`Unsettled::CountDisagrees`] blocks that ray
///   (`topo`'s `PointInSolidError::RootCountDisagrees`) and another may settle.
///
/// **So this door refuses over a BAND around a tangency, and the band is
/// wide.** A caller reading "a tangent ray grazes" will assume a
/// measure-zero nuisance; it is not, for the same reason the cone arm's
/// apex refusal is not. Where the band surrounds a feature of the BODY —
/// the tube's top and bottom circles, whose tangent plane is
/// perpendicular to the axis — a near-horizontal ray from any point
/// within a few tenths of a millimetre of that circle on a unit-sized
/// torus reads in it at the default ε. `point_in_solid` sets such a ray
/// aside and another answers, so the band leaves no shell about the body
/// (`bool3_torus_doors::the_clamp_floor_clears_the_shell_about_the_top_circle`).
///
/// # Errors
///
/// [`RootRefusal::Escalated`] — an in-band classifying sign, which the
/// caller wraps in its own error type — and [`RootRefusal::Unsettled`],
/// a count the ladder does not certify, crossings that its roots do not part
/// ([`Unsettled::Unparted`]), or one whose place is not shown
/// ([`Unsettled::Reach`]).
pub fn line_torus_roots<T: Decide>(
    line: geom::Line<T>,
    torus: geom::Line<T>,
    major_radius: T,
    minor_radius: T,
    band: Band,
) -> Result<QuarticRoots<T>, RootRefusal> {
    let ext = major_radius + minor_radius;
    let LineTorusQuartic { p, q_hat, s, shift } =
        LineTorusQuartic::of(line, torus, major_radius, minor_radius);
    match depressed_quartic_roots(p, q_hat, s, ext, &crate::rows::LINE_TORUS, band)? {
        // The depression undone (`t = y − b`), where to look for each crossing.
        Roots::Certified(ys) => {
            super::torus_place::LineOnTorus::new(line, torus, (major_radius, minor_radius))
                .crossings(&ys.map(|y| y - shift))
        }
        Roots::Miss => Ok(Roots::Miss),
    }
}

/// **Where a line's distance off a ring torus may turn**: the advances, in
/// order, at which the quartic [`line_torus_roots`] solves is stationary,
/// so between two neighbours it takes each value at most once. They are
/// places, computed at the values' middles, and prove nothing: a reader
/// decides on the surface at each. A pair of turns too close for the
/// cubic to tell apart is left out, the quartic being flat between them.
#[must_use]
pub fn line_torus_turns<T: Decide>(
    line: geom::Line<T>,
    torus: geom::Line<T>,
    major_radius: T,
    minor_radius: T,
) -> Vec<f64> {
    let quartic = LineTorusQuartic::of(line, torus, major_radius, minor_radius);
    let place = |x: T| x.middle().unwrap_or(f64::NAN);
    let shift = place(quartic.shift);
    crate::quartic::depressed_quartic_turns(place(quartic.p), place(quartic.q_hat))
        .into_iter()
        .map(|y| y - shift)
        .collect()
}

/// **The depressed quartic [`line_torus_roots`] solves**: its
/// coefficients `p`, `q̂`, `s` (that function's docs) and the shift
/// `b = (q − c)·d` it was depressed by (`t = y − b`).
#[derive(Clone, Copy, Debug)]
pub struct LineTorusQuartic<T> {
    /// The `y²` coefficient.
    pub p: T,
    /// The `y` coefficient.
    pub q_hat: T,
    /// The constant term.
    pub s: T,
    /// The depression's shift.
    pub shift: T,
}

impl<T: Decide> LineTorusQuartic<T> {
    /// The line's quartic against the torus `(center, axis, R, r)`: the
    /// one formation, which [`line_torus_roots`] solves and
    /// [`line_torus_quartic`] hands a pin.
    pub(crate) fn of(
        line: geom::Line<T>,
        torus: geom::Line<T>,
        major_radius: T,
        minor_radius: T,
    ) -> Self {
        let geom::Line { origin: q, dir: d } = line;
        let geom::Line {
            origin: center,
            dir: axis,
        } = torus;
        let w0 = q - center;
        let e = d.get().dot(axis.get());
        let shift = w0.dot(d.get());
        // The component of `q − c` perpendicular to the ray: its norm is
        // the line's distance from the centre and its axial part is the
        // height at the line's closest approach.
        let perp = w0 - d.get() * shift;
        // About that approach `|q|² = y² + |perp|²`, the direction unit,
        // and the height is `e·y + perp·â`.
        let norm2 = Powers(vec![perp.norm_squared(), T::zero(), T::one()]);
        let height = Powers(vec![perp.dot(axis.get()), e]);
        let radial = norm2.minus(&height.squared());
        // By the centre: the line's closest approach is anywhere, so its
        // terms are not the tube's size, and by the axis the tube's
        // `(R² + r²)²` is the larger of the two associations' terms.
        let quartic = torus_by_centre(
            centre_radii(major_radius, minor_radius),
            &norm2,
            &radial,
            &Unweighted,
        );
        Self {
            p: quartic.at(2),
            q_hat: quartic.at(1),
            s: quartic.at(0),
            shift,
        }
    }
}

/// [`LineTorusQuartic::of`], for a pin outside this crate.
#[cfg(any(test, feature = "test-support"))]
#[must_use]
pub fn line_torus_quartic<T: Decide>(
    line: geom::Line<T>,
    torus: geom::Line<T>,
    major_radius: T,
    minor_radius: T,
) -> LineTorusQuartic<T> {
    LineTorusQuartic::of(line, torus, major_radius, minor_radius)
}

/// **How far along a line its roots against a cone lie from its point
/// `e` off the apex** (`EdgeFacePose::ConeApexSpread`, a length): the
/// cone's quadric form along `e + τ·dir`, read about `e` itself,
/// `Q(e,e) + 2τ·Q(e,dir) + τ²·Q(dir,dir)` with
/// `Q(x,y) = cos²α(x·y − (x·â)(y·â)) − sin²α(x·â)(y·â)`. Every term is
/// built from the small `e`, so nothing cancels: its roots `τ±` give the
/// spread `max |τ±|·|dir|`, and where it has none the line's closest
/// approach `|Q(e,dir)/Q(dir,dir)|·|dir|` stands for them. Along the axis
/// it is the line's offset itself. A degenerate `Q(dir,dir)` (a ruling)
/// is the lead rung's, read before.
pub(super) fn apex_root_spread<T: Decide>(
    e: geom_core::Vec3<T>,
    dir: geom_core::Vec3<T>,
    (axis, slope): (geom_core::Vec3<T>, geom::ConeSlope<T>),
) -> T {
    let (ss, cc) = slope.squares();
    let q = |x: geom_core::Vec3<T>, y: geom_core::Vec3<T>| {
        let (xa, ya) = (x.dot(axis), y.dot(axis));
        cc * (x.dot(y) - xa * ya) - ss * xa * ya
    };
    let (a, b, c) = (q(dir, dir), q(e, dir), q(e, e));
    // No real roots: the closest approach, `disc` read as zero.
    let root = (b.powi(2) - a * c).max(T::zero()).sqrt();
    let speed = dir.norm();
    let (t1, t2) = ((T::zero() - b + root) / a, (T::zero() - b - root) / a);
    t1.abs().max(t2.abs()) * speed
}

/// **Which way a line crosses a double cone**: into it or out of it, as the
/// residual falls or climbs there. The residual is a quadratic's sign along the
/// line, so a line has no more than one crossing of each way: one that crosses
/// both nappes comes out of the one and goes into the other.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ConeWay {
    /// The residual falls.
    In,
    /// It climbs.
    Out,
}

/// What [`line_cone_roots`] reads a line's run against a cone.
#[derive(Clone, Copy, Debug)]
pub enum ConeRoots<T> {
    /// Two definite roots of the line's own parameter, on the run or past
    /// it, in [`Centred::roots`]' order, either way round along the line, its
    /// `a` of either sign: the one where the line goes into the double cone
    /// ([`ConeWay::In`]), then the one where it comes out. A reader that wants
    /// them as they come along the line sorts them.
    Two([T; 2]),
    /// The run goes one way across the cone, and so meets it once at most: the
    /// one root that can be on it, on the run or past it, and which of the
    /// line's two it is. The other, where there is one, is off the run, and a
    /// run that holds both reads [`ConeRoots::Two`].
    One(T, ConeWay),
    /// The run reaches the apex, where the cone has no tangent plane: the
    /// line's one root, a double one, at the end the apex is decided at,
    /// else at the line's foot from it. An edge reads it as its incidence
    /// with the apex vertex; a ray as a root with no side, and so no
    /// crossing of a face that does not hold the apex.
    Apex(T),
    /// A definite miss.
    Miss,
}

#[cfg(test)]
impl<T: geom_core::Real> ConeRoots<T> {
    /// The answer as an edge reads it: the apex's double root an
    /// incidence, placed twice.
    fn edge(self) -> CircleRoots<T> {
        match self {
            Self::Two(ts) => Roots::<T, 2>::all(ts).widen(),
            Self::One(t, _) => Roots::<T, 1>::all([t]).widen(),
            Self::Apex(t) => Roots::<T, 2>::all([t, t]).widen(),
            Self::Miss => CircleRoots::Miss,
        }
    }
}

/// **The certified roots of the LINE `origin + dir·t` against a CONE**,
/// over the run `(t0, t1)` of the line's parameter: the one reading of a
/// line against a cone, which an edge reads over its span and a ray over
/// the run of its line inside the ball holding the face. The cone's
/// quadric form along it is the quadratic [`line_cone_quadratic`]
/// `G = A s² + 2B s + C`, read from a point of the line beside the run,
/// whose zero set is the double cone. An apex past the rounding reach of the run
/// is read by none of them ([`Unsettled::KernelLimit`]). Its rungs, each a
/// length:
///
/// - **`EdgeFacePose::ConeApex`** — the run's distance from the apex.
///   Not definitely positive: the run reaches the apex, where the cone's
///   gradient vanishes. A run that ends there (an end's distance Zero)
///   and is no ruling meets the cone at that end alone, its residual
///   `A·(t − t_end)²`: one double root at the end. A run through the
///   apex inside it is the same double root at its foot there
///   ([`ConeRoots::Apex`]).
/// - **`EdgeFacePose::ConeApexSpread`** — within the band of the apex is
///   not at it: how far along the line its roots lie from the point the
///   double root is placed at, the end or the foot ([`apex_root_spread`],
///   read about that point, so exact to rounding). Not definitely in the
///   band (a needle cone and a line near its axis), or in the band's
///   gap: the lane refuses [`Unsettled::AtApex`] rather than place the
///   roots there.
/// - **`EdgeFacePose::ConeAcross`** — whether the run meets the cone only by
///   crossing it. Shown by [`one_way`], it has one root on the run at most, read
///   without the lead's sign ([`ConeRoots::One`]), so a line parallel to a
///   generator is answered wherever it crosses the cone. Not shown, the rungs
///   below read the run, and two roots or a miss are the same answer.
/// - **`EdgeFacePose::ConeLead`** — `A/|dir|²`, how far the line's direction
///   is off a generator's, levered by the run's reach from the apex's foot,
///   where the line passes nearest to the generator it would lie on: how far
///   it parts from a parallel to one over the run. Zero:
///   the quadratic degenerates (a ruling, or a line parallel to one) and
///   the lane does not answer ([`Unsettled::Degenerate`]).
/// - **`EdgeFacePose::ConeDepth`** — how far past the cone the line's vertex
///   `t*` stands, on the side that two roots need: inside it where `A` is
///   positive, and outside, between the two nappes, where it is negative. It is
///   `|G(t*)| = disc/|A|`, over the factor between `G` and the
///   residual there ([`cone_factor`]), read at the run's nearest point to
///   it. On the run it is the residual itself. Positive: two roots, read
///   on that arm alone; Zero: a tangency, [`Unsettled::Tangency`];
///   Negative: a miss.
///
/// # Errors
///
/// A rung other than the spread in band, with its diagnostics.
pub fn line_cone_roots<T: crate::ScalarLanes>(
    line: geom::Line<T>,
    (cone, slope): (geom::Line<T>, geom::ConeSlope<T>),
    (t0, t1): (T, T),
    band: Band,
) -> Result<Result<ConeRoots<T>, Unsettled>, Indeterminate> {
    use super::pose::{Answers, ConeRead, PoseRefusal, PoseRung};
    // The cone as a surface for the within-band reader, which reads it by
    // its apex and axis alone: the frame stands about the cone's decided
    // axis, its reference any direction squared to it, no decision.
    let held = geom::Cone::at_apex(
        geom::Frame::of_motion(&geom_core::RigidMotion::squared_about_stated(
            cone.origin,
            cone.dir,
            cone.dir.get().orthonormal_basis().0,
        )),
        slope,
    );
    if super::pose::beside_the_apex(line, &held, (t0, t1), band).is_err() {
        return Ok(Err(Unsettled::KernelLimit));
    }
    let surface = geom::Surface::Cone(held);
    let carrier = geom::Curve3::Line(line);
    let span = crate::curve_pair::Span::new(&carrier, (t0, t1));
    let lies = || super::pose::within(&span, &surface, band);
    let read = || match super::pose::line_cone_read(line, (cone, slope), (t0, t1), &lies, band) {
        Ok(ConeRead::OneWay(across)) => Ok(Ok(ConeRoots::One(
            cone_root(line, (cone, slope), (t0, t1), across),
            across.way,
        ))),
        // A ruling, or a line parallel to one that goes no one way across the
        // cone: the quadratic degenerates.
        Ok(ConeRead::Lies(_) | ConeRead::Parallel) => Ok(Err(Unsettled::Degenerate)),
        Ok(ConeRead::Through { at, .. }) => Ok(Ok(ConeRoots::Apex(at))),
        // The apex or its spread in band: refused as the rung refused it.
        Ok(ConeRead::ApexUndecided {
            why:
                PoseRefusal::InBand {
                    rung: PoseRung::ApexSpread,
                    ..
                },
            ..
        }) => Ok(Err(Unsettled::AtApex)),
        Ok(ConeRead::ApexUndecided {
            why: PoseRefusal::InBand { diag, .. },
            ..
        }) => Err(diag.reading()),
        Ok(ConeRead::ApexUndecided { .. }) => Ok(Err(Unsettled::AtApex)),
        Ok(ConeRead::Apart) => Ok(Ok(ConeRoots::Miss)),
        Ok(ConeRead::Graze { .. }) => Ok(Err(Unsettled::Tangency)),
        Ok(ConeRead::Two { disc }) => Ok(Ok(ConeRoots::Two(cone_roots(
            line,
            (cone, slope),
            (t0, t1),
            disc,
        )))),
        // A spread past or in the band is the apex's, refused typed,
        // never escalated.
        Err(
            PoseRefusal::Meter {
                rung: PoseRung::ApexSpread,
                ..
            }
            | PoseRefusal::InBand {
                rung: PoseRung::ApexSpread,
                ..
            },
        ) => Ok(Err(Unsettled::AtApex)),
        Err(refusal) if let Some(why) = refusal.unsettled() => Ok(Err(why)),
        Err(PoseRefusal::InBand { diag, .. }) => Err(diag.reading()),
        // The reader's kernel limit: nothing decides whether the run lies
        // on the cone.
        Err(PoseRefusal::KernelLimit(_)) => Ok(Err(Unsettled::KernelLimit)),
        Err(other) => unreachable!("the cone's rungs refuse in band only: {other:?}"),
    };
    super::pose::past_a_clearance(
        super::pose::off_the_cone(line, (cone, slope), (t0, t1), band),
        || Ok(Ok(ConeRoots::Miss)),
        read,
        // Roots read past the run are no crossing of a face to the reader, as a
        // clear run is none, so nothing rests on which of the two it is told. What
        // the reading leaves is no part of a leaf's record either. Its readers are
        // rays, `topo`'s `ray_walk::walk` and `side_reader::side_at_infinity`, each
        // ray one attempt of `k_stats::read_in_turn`, which records the one answer.
        |read| match read {
            Ok(Ok(ConeRoots::Miss)) => Answers::Shown,
            Ok(Ok(_)) => Answers::Moot,
            _ => Answers::Unsaid,
        },
    )
}

/// **The line × cone method**: a crossing line's two roots, on the depth's
/// definitely positive arm, in [`Centred::roots`]' order. Each is read twice
/// off the quadratic ([`line_cone_quadratic`]), formed at another place each
/// time. A quadratic's roots are right to the rounding of its three terms at the
/// root, which are products of the lengths it is formed from, and off the wall
/// by that over the wall's radius there.
///
/// - **From the run's nearest point to the apex.** A root on the run is no
///   nearer to the apex than that point, so no length is over twice the root's
///   own distance `D` from the apex, however far along the run the other root
///   is. Formed by the vertex instead, a root beside the apex would be read
///   across half the distance to the other.
/// - **Again at the place found.** On a narrow cone, of half-angle `α`, `D` is
///   many times the radius `ρ = D sin α` there. Formed about the place found,
///   every length is the radius there, and the root is off the wall by a
///   rounding of it. Once is enough: the first reading is off by a rounding of
///   `D²/ρ = ρ/sin²α`, under the radius itself on every cone of more than a
///   hundred-millionth of a radian, so the radius at the place found is the
///   root's.
///
/// Over a box, each place is one number ([`placed`]), and the readings of one
/// number are met:
///
/// - **The discriminant's three**: `decided`, which the depth was decided
///   positive on, and the one of each form here. It is one number wherever the
///   quadratic is formed. A root is read over a divisor that is no less than its
///   square root, so `decided` keeps the divisor off zero where the other two
///   boxes reach it.
/// - **A root's two**: the second is the narrower at most poses, since where `A`'s
///   box is wide against its size, beside a generator's direction, it divides by
///   `A` only where the vertex is no farther off than the place found. The first
///   is the narrower at some, and the meet is as narrow as either.
fn cone_roots<T: Decide>(
    line: geom::Line<T>,
    (cone, slope): (geom::Line<T>, geom::ConeSlope<T>),
    run: (T, T),
    decided: T,
) -> [T; 2] {
    let about = |place: T| cone_quadratic_from(line, (cone, slope), placed(place));
    let first = about(line.param_within(cone.origin, super::ascending(run)));
    let disc = T::meet_readings(first.disc(), || decided);
    let found = first.roots(disc);
    core::array::from_fn(|which| {
        let near = about(found[which]);
        let disc = T::meet_readings(near.disc(), || disc);
        T::meet_readings(near.roots(disc)[which], || found[which])
    })
}

/// **The greatest factor of the quadratic over the residual on a run**, a length
/// ([`line_cone_quadratic`]): `G = res·(ρ cos α + |h| sin α)` in magnitude, and
/// the factor is convex along the line, so its greatest is at an end. By the
/// apex's distance alone a needle's would be as far off as its apex.
pub(super) fn cone_factor<T: Decide>(
    line: geom::Line<T>,
    (cone, slope): (geom::Line<T>, geom::ConeSlope<T>),
    (lo, hi): (T, T),
) -> T {
    factor_at(line, (cone, slope), lo).max(factor_at(line, (cone, slope), hi))
}

/// The quadratic's factor over the residual at the line's point `t`
/// ([`cone_factor`]): nothing at the apex, and nowhere else.
pub(super) fn factor_at<T: Decide>(
    line: geom::Line<T>,
    (cone, slope): (geom::Line<T>, geom::ConeSlope<T>),
    t: T,
) -> T {
    let (sin, cos) = slope.sin_cos();
    let p = line.at(t);
    let height = (p - cone.origin).dot(cone.dir.get());
    cone.distance(p) * cos + height.abs() * sin
}

/// **A run that goes one way across a cone** ([`one_way`]).
pub(super) struct OneWay<T> {
    /// The least of half the quadratic's slope over the run, positive where
    /// the slope keeps one sign there.
    pub(super) least: T,
    /// How far the run clears the reading, a length.
    pub(super) clear: T,
    /// Half the quadratic's slope at the run's start, of the sign that it keeps
    /// where the run clears.
    start: T,
}

/// **How a run that clears goes across the cone** ([`OneWay::across`]).
#[derive(Clone, Copy, Debug)]
pub(super) struct Across<T> {
    /// Which way.
    pub(super) way: ConeWay,
    /// The least of half the quadratic's slope over the run, in magnitude.
    least: T,
}

impl<T: Decide> OneWay<T> {
    /// What a run that clears is shown to do. Any place of the run says which way
    /// it goes, and any member of a box. `None` where the slope read has no sign,
    /// which the reading of a run that clears never gives.
    pub(super) fn across(&self) -> Option<Across<T>> {
        let start = self.start.middle()?;
        let way = if start < 0.0 {
            ConeWay::In
        } else {
            (start > 0.0).then_some(ConeWay::Out)?
        };
        Some(Across {
            way,
            least: self.least,
        })
    }
}

/// The least magnitude of what reads `ends` at a run's two ends and is linear
/// between: negative where they differ in sign.
fn least_between<T: Decide>([x, y]: [T; 2]) -> T {
    x.min(y).max(T::zero() - x.max(y))
}

/// **Whether a line's run goes one way across a cone**, off the apex: the
/// quadratic `G = A s² + 2B s + C` ([`line_cone_quadratic`]) is monotone over
/// the run where its slope `2(A s + B)` keeps one sign, and has then one root
/// there at most.
///
/// - The slope is linear, so half its least over the run, `m`, is read at the
///   ends ([`least_between`]).
/// - At a root the residual's own slope is `G`'s over the factor between them,
///   at most `factor` over the run ([`cone_factor`]): at least `2m/factor`. The
///   margin is that slope over the run's length `ℓ`, by half, a length: a run
///   that clears it crosses the cone at a root, and grazes it nowhere.
/// - The margin takes off `|A|·ℓ`, what `A s + B` changes by over the run:
///   `(m − |A|ℓ)·ℓ/factor`. So the line's other root, where it has one, is
///   farther past the run than the run is long.
///
/// `A` is taken in magnitude and divides nothing. At `A = 0`, a line parallel to
/// a generator, the slope is one over the whole line.
pub(super) fn one_way<T: Decide>(centred: &Centred<T>, (lo, hi): (T, T), factor: T) -> OneWay<T> {
    let [a, b, _] = centred.coeffs;
    let ends = [lo, hi].map(|t| a * (t - centred.shift) + b);
    let least = least_between(ends);
    let length = hi - lo;
    let steady = least - a.abs() * length;
    OneWay {
        least,
        clear: steady * length / factor,
        start: ends[0],
    }
}

/// **How far a line's run stands off a cone at the least**, a bound under it:
/// the quadratic's least magnitude over the run, on the factor between it and
/// the residual ([`cone_factor`]). Negative where the ends stand on two sides.
///
/// Where the ends have one sign, the quadratic is least at the nearer to the cone,
/// or at its vertex where the run holds that. The vertex is then past an end by
/// `g²/|A|`, `g` half the slope there, and the least of the two slopes is no more
/// than half of `|A|ℓ`, what they differ by: so by no more than `gℓ/2`. A run
/// that goes one way has no vertex on it, and the bound is its least.
///
/// A line parallel to a generator beside its own nappe stands off the cone by
/// one distance all along, and no other rung reads it.
pub(super) fn cone_stand_off<T: Decide>(
    line: geom::Line<T>,
    cone: (geom::Line<T>, geom::ConeSlope<T>),
    run: (T, T),
) -> T {
    let (lo, hi) = super::ascending(run);
    let centred = line_cone_quadratic(line, cone.0, cone.1, (lo, hi));
    let [a, b, c] = centred.coeffs;
    let two = T::from_f64(2.0);
    let at = [lo, hi].map(|t| t - centred.shift);
    let ends = at.map(|s| (a * s + two * b) * s + c);
    let turned = T::zero() - least_between(at.map(|s| a * s + b));
    let dip = turned.max(T::zero()) * (hi - lo) / two;
    (least_between(ends) - dip) / cone_factor(line, cone, (lo, hi))
}

/// **The one root of a run shown to go one way across the cone**
/// ([`one_way`]): the root nearer the point the quadratic is read from,
/// `−C/(B ± √disc)` with `B`'s sign ([`crate::quartic::quadratic_near_root`]),
/// which divides by no `A`.
///
/// The quadratic is read from the run's nearest point to the apex. A root
/// beside the apex, where the factor between the quadratic and the distance
/// falls to nothing, then has the digits of its own lengths.
///
/// `√disc` is `|A s + B|` at a root `s`, so at least the run's `least` slope
/// where the run has one. `disc` is held to that floor, which moves no root
/// that is on the run. Where the run has none and `disc` is under the floor,
/// what is read is past an end of the run. Take `B > 0` (the other sign
/// mirrors it), `s₀ ≤ 0` the run's start and `m ≤ A s₀ + B` the floor: `G` keeps
/// one sign over the run, so `C = G(0) > 0` and, `A` being positive as `disc <
/// B²`, `G(s₀) > 0` gives `C > |s₀|·(2B − A|s₀|) ≥ |s₀|·(B + m)`.
///
/// Over a box, the slope's least here is met with the one that the run was
/// `shown` to go one way by, and `B`, which is half the slope at a point of the
/// run, is held past it on its side. So no divisor's box holds zero, where the
/// slope as it is formed here can.
fn cone_root<T: Decide>(
    line: geom::Line<T>,
    (cone, slope): (geom::Line<T>, geom::ConeSlope<T>),
    run: (T, T),
    shown: Across<T>,
) -> T {
    let run = super::ascending(run);
    let near = beside(line.param_within(cone.origin, run), run);
    let centred = cone_quadratic_from(line, (cone, slope), near);
    let least = one_way(&centred, run, T::one()).least;
    let least = T::meet_readings(least, || shown.least);
    let disc = centred.disc().max(least.max(T::zero()).powi(2));
    let [_, b, c] = centred.coeffs;
    let b = T::meet_readings(b, || match shown.way {
        ConeWay::In => b.min(T::zero() - least),
        ConeWay::Out => b.max(least),
    });
    centred.shift + crate::quartic::quadratic_near_root(b, c, disc)
}

#[cfg(test)]
#[allow(clippy::panic)]
mod wall_root_rows {
    //! [`line_wall_roots`]' two rungs are lengths: the axis-parallel
    //! rung reads the line's drift off its distance from the axis over
    //! the run its caller reads, so a wall's size does not decide it.

    use super::*;
    use geom_core::{Band, Tol};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap_or_else(|e| panic!("the witness band: {e:?}"))
    }

    /// The roots of the line `q + d·t` on the wall of radius `r` about
    /// the `z` axis, over a run of `span`.
    fn roots(q: Point3<f64>, d: Vec3<f64>, r: f64, span: f64) -> WallRoots<f64> {
        let z = Vec3::new(0.0, 0.0, 1.0);
        line_wall_roots(
            geom::Line {
                origin: q,
                dir: geom::stated_direction(d),
            },
            geom::Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: geom::stated_direction(z),
            },
            r,
            span,
            band(),
        )
        .unwrap_or_else(|f| panic!("the rungs decide: {f:?}"))
    }

    /// **A ray straight across a wide wall's axis has its two roots.**
    /// The radius is `1/ε`, so the retired `|d⊥|²/2r` read `ε/2` here,
    /// in the zero band, and the wall arm skipped every ray of the
    /// schedule: a point on the axis of a rod that wide read `Out`
    /// (a scaled oblique rod at ε = 1e-6).
    #[test]
    fn a_ray_across_a_wide_walls_axis_has_both_roots() {
        let r = 1.0 / Tol::witness().eps();
        let got = roots(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, 0.0),
            r,
            4.0 * r,
        );
        let WallRoots::Two([t0, t1]) = got else {
            panic!("both roots: {got:?}");
        };
        assert!(
            (t0 + r).abs() <= r * 1e-15 && (t1 - r).abs() <= r * 1e-15,
            "the roots are the radius either side: {t0}, {t1}"
        );
    }

    /// **A near-axis ray's in-span exit root is right to its row's ε.**
    /// Each line runs all but parallel to the axis, so the lead
    /// `|d⊥|²` is tiny, and its exit root's numerator `−b + √disc`
    /// cancels: spelled that way, the root is off by `1.1e-11` (against
    /// ε = 1e-12) and `8.4e-8` (against ε = 1e-9), where
    /// [`quadratic_roots`]' `c/(−b − √disc)` is off by `4.5e-14` and
    /// `4.5e-11`. Each expected root is the exact root of the row's own
    /// `f64` data, rounded once.
    #[test]
    fn a_near_axis_rays_exit_root_is_right_to_the_band() {
        let tol = Tol::witness();
        let z = Vec3::new(0.0, 0.0, 1.0);
        let rows = [
            // ε, radius, q, d⊥, span, the exit root
            (
                1e-12,
                0.5,
                (0.484_375, 0.0625),
                (2f64.powi(-18), 2f64.powi(-19)),
                4096.0,
                2_878.535_214_595_601,
            ),
            (1e-9, 1e3, (999.0, 0.0), (1e-6, 0.0), 2e6, 1e6),
        ];
        let mut off = Vec::new();
        for (eps, r, (qx, qy), (dx, dy), span, exit) in rows {
            let band =
                Band::linear_at(tol, eps).unwrap_or_else(|e| panic!("the band at {eps}: {e:?}"));
            let d = Vec3::new(dx, dy, (1.0 - dx * dx - dy * dy).sqrt());
            let got = line_wall_roots(
                geom::Line {
                    origin: Point3::new(qx, qy, 0.0),
                    dir: geom::stated_direction(d),
                },
                geom::Line {
                    origin: Point3::new(0.0, 0.0, 0.0),
                    dir: geom::stated_direction(z),
                },
                r,
                span,
                band,
            )
            .unwrap_or_else(|f| panic!("the rungs decide at {eps}: {f:?}"));
            let WallRoots::Two([_, t1]) = got else {
                panic!("both roots at {eps}: {got:?}");
            };
            if (t1 - exit).abs() > eps {
                off.push(format!(
                    "at ε = {eps}: {t1} against {exit}, off by {:e}",
                    (t1 - exit).abs()
                ));
            }
        }
        assert!(off.is_empty(), "the exit roots: {off:?}");
    }

    /// **A ray started far from a thin wall keeps its roots.** A ray
    /// `D` out from the axis of a wall of radius `r`, across it `x0` off
    /// the axis, crosses it at `D ∓ √(r² − x0²)`, `D = 900` m, inside the
    /// session box. Read from where the ray is stated, the residual
    /// `D² + x0² − r²` loses `u·D²` against `r²`: a unit wall loses about
    /// `10⁻¹⁰` m of its root, a 1 mm wall about `10⁻⁷` m. Read about the
    /// ray's closest approach to the axis, each is right to `10⁻¹²` m.
    #[test]
    fn a_ray_from_far_keeps_a_walls_roots() {
        for (big, r, x0) in [(900.0, 1.0_f64, 0.6), (900.0, 1e-3, 6e-4)] {
            let half = (r * r - x0 * x0).sqrt();
            let (q, d) = (Point3::new(x0, -big, 0.3), Vec3::new(0.0, 1.0, 0.0));
            let z = Vec3::new(0.0, 0.0, 1.0);
            let got = line_wall_roots(
                geom::Line {
                    origin: q,
                    dir: geom::stated_direction(d),
                },
                geom::Line {
                    origin: Point3::new(0.0, 0.0, 0.0),
                    dir: geom::stated_direction(z),
                },
                r,
                4.0 * big,
                band(),
            );
            let Ok(WallRoots::Two([t0, t1])) = got else {
                panic!("both roots {big} out: {got:?}");
            };
            let off = (t0 - (big - half)).abs().max((t1 - (big + half)).abs());
            assert!(
                off <= 1e-12,
                "{big} out: the roots {t0}, {t1} are off by {off:e}"
            );
        }
    }

    /// **The sphere's and the cone's quadratics keep their roots from
    /// far too**: a 1 mm ball 900 m out, and the right cone about `z`
    /// (`x² + y² = z²`) crossed at height 1, `x0 = 0.6` off its axis,
    /// 900 m out, each inside the session box.
    #[test]
    fn a_ray_from_far_keeps_a_spheres_and_a_cones_roots() {
        let d = Vec3::new(0.0, 1.0, 0.0);
        let (big, r, x0) = (900.0, 1e-3_f64, 6e-4);
        let half = (r * r - x0 * x0).sqrt();
        let got = line_sphere_roots(
            geom::Line {
                origin: Point3::new(x0, -big, 0.0),
                dir: geom::stated_direction(d),
            },
            Point3::new(0.0, 0.0, 0.0),
            r,
            band(),
        )
        .unwrap_or_else(|e| panic!("the sphere's disc decides: {e:?}"));
        let WallRoots::Two([t0, t1]) = got else {
            panic!("both of the sphere's roots: {got:?}");
        };
        let off = (t0 - (big - half)).abs().max((t1 - (big + half)).abs());
        assert!(
            off <= 1e-12,
            "the sphere's roots {t0}, {t1} are off by {off:e}"
        );
        let big = 900.0;
        let half = (1.0 - 0.36_f64).sqrt();
        let cone = line_cone_quadratic(
            geom::Line {
                origin: Point3::new(0.6, -big, 1.0),
                dir: geom::stated_direction(d),
            },
            geom::Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
            },
            geom::ConeSlope::fixture(1.0),
            (0.0, 2.0 * big),
        );
        let ts = cone.roots(cone.disc());
        let (t0, t1) = (ts[0].min(ts[1]), ts[0].max(ts[1]));
        let off = (t0 - (big - half)).abs().max((t1 - (big + half)).abs());
        assert!(
            off <= 1e-12,
            "the cone's roots {t0}, {t1} are off by {off:e}"
        );
    }

    /// **A body far from the origin is read at its own scale.** A wall
    /// and a ball of radius 0.3 centred at `(990.12…, −985.43…, 970.56…)`,
    /// near the session box's corner, each crossed by lines stated at
    /// their own foot, 0.21 from the axis or the centre, turned through
    /// the full circle: every root's point lies within `2·10⁻¹⁴` m of
    /// the surface, judged in exact rationals on the stored data. The
    /// offset is `(q − centre) + d·shift`, whose rounding is the line's
    /// distance from the body; formed as `(q + d·shift) − centre` it
    /// rounds at the coordinates', and the points stand `8·10⁻¹⁴` m off.
    #[test]
    fn a_body_far_from_the_origin_is_read_at_its_own_scale() {
        use crate::exact_q::Q;
        let c = Point3::new(990.123_456_7, -985.432_1, 970.567_8);
        let r = 0.3;
        let z = Vec3::new(0.0, 0.0, 1.0);
        let mut worst: f64 = 0.0;
        for k in 0..24 {
            let th = core::f64::consts::TAU * f64::from(k) / 24.0 + 0.1;
            let n = Vec3::new(th.cos(), th.sin(), 0.0);
            let along = Vec3::new(-th.sin(), th.cos(), 0.0);
            for kind in ["wall", "ball"] {
                let lift = if kind == "wall" {
                    0.01 * f64::from(k)
                } else {
                    0.0
                };
                let q = c + n * (0.7 * r) + z * lift;
                let d = (along + z * 0.3).normalize();
                let line = geom::Line {
                    origin: q,
                    dir: geom::stated_direction(d),
                };
                let got = if kind == "wall" {
                    line_wall_roots(
                        line,
                        geom::Line {
                            origin: c,
                            dir: geom::stated_direction(z),
                        },
                        r,
                        2.0,
                        band(),
                    )
                    .map_err(|f| format!("{f:?}"))
                } else {
                    line_sphere_roots(line, c, r, band()).map_err(|f| format!("{f:?}"))
                };
                let Ok(WallRoots::Two(ts)) = got else {
                    panic!("{kind} {k}: two roots, got {got:?}");
                };
                let dir = line.dir.get();
                for t in ts {
                    let p = [q.x, q.y, q.z]
                        .iter()
                        .zip([dir.x, dir.y, dir.z])
                        .map(|(&qi, di)| Q::of(qi).add(&Q::of(di).mul(&Q::of(t))))
                        .collect::<Vec<_>>();
                    let cs = [c.x, c.y, c.z];
                    let axes = if kind == "wall" { 2 } else { 3 };
                    let mut rho2 = Q::of(0.0);
                    for i in 0..axes {
                        let o = p[i].sub(&Q::of(cs[i]));
                        rho2 = rho2.add(&o.mul(&o));
                    }
                    let residual = rho2.sub(&Q::of(r).mul(&Q::of(r)));
                    worst = worst.max(residual.ratio(&Q::of(2.0 * r)).abs());
                }
            }
        }
        assert!(worst <= 2e-14, "a root stands {worst:e} m off its surface");
    }

    /// **A ball read from a line stated far along itself keeps its roots
    /// on the ball to the parameter's own spacing.** A ball of radius 0.3
    /// at `(0.123, −0.456, 0.789)`, crossed 0.21 from its centre by lines
    /// stated 700 m and more back along themselves at inexact distances:
    /// every root's point lies within three quarters of a floor of the
    /// ball, the floor `2·10⁻¹⁴` m plus one spacing of the root's own `f64`
    /// (about `10⁻¹³` m at 700), judged in exact rationals; measured, half
    /// a floor. The quadratic's `b`, read at the rounded shift, carries the
    /// shift's rounding back into the roots: taken as zero because the
    /// foot makes it zero in the reals, the roots stand nine tenths of a
    /// floor off.
    #[test]
    fn a_ball_read_from_a_line_stated_far_along_itself_keeps_its_roots() {
        use crate::exact_q::Q;
        let c = Point3::new(0.123, -0.456, 0.789);
        let r = 0.3;
        let mut worst: f64 = 0.0;
        for k in 0..24 {
            let th = core::f64::consts::TAU * f64::from(k) / 24.0 + 0.3;
            let n = Vec3::new(th.cos(), th.sin(), 0.0);
            let d = Vec3::new(-th.sin(), th.cos(), 0.37).normalize();
            let n = (n - d * n.dot(d)).normalize();
            let foot = c + n * (0.7 * r);
            let q = foot - d * (700.0 + 7.31 * f64::from(k));
            let line = geom::Line {
                origin: q,
                dir: geom::stated_direction(d),
            };
            let got = line_sphere_roots(line, c, r, band());
            let Ok(WallRoots::Two(ts)) = got else {
                panic!("{k}: two roots, got {got:?}");
            };
            let dir = line.dir.get();
            for t in ts {
                let mut rho2 = Q::of(0.0);
                for (qi, di, ci) in [(q.x, dir.x, c.x), (q.y, dir.y, c.y), (q.z, dir.z, c.z)] {
                    let o = Q::of(qi).add(&Q::of(di).mul(&Q::of(t))).sub(&Q::of(ci));
                    rho2 = rho2.add(&o.mul(&o));
                }
                let residual = rho2.sub(&Q::of(r).mul(&Q::of(r)));
                let off = residual.ratio(&Q::of(2.0 * r)).abs();
                let spacing = f64::EPSILON * t.abs();
                worst = worst.max(off / (2e-14 + spacing));
            }
        }
        assert!(
            worst <= 0.75,
            "a root stands {worst} times its floor off the ball"
        );
    }

    /// **The axis-parallel rung reads the drift over the run.** A ray
    /// from a point of a unit wall, tilted outward so that over a unit run
    /// it drifts `ε/4` from the axis, stays inside the band there and is
    /// axis-parallel; tilted to drift `4Kε`, it is not, and has the root it
    /// starts at.
    #[test]
    fn the_axis_parallel_rung_reads_the_drift_over_the_run() {
        let tol = Tol::witness();
        let ray = |drift: f64| Vec3::new(drift, 0.0, 1.0).normalize();
        let q = Point3::new(1.0, 0.0, 0.0);
        let near = roots(q, ray(tol.eps() / 4.0), 1.0, 1.0);
        assert!(
            matches!(near, WallRoots::AxisParallel),
            "a drift of ε/4 over the run: {near:?}"
        );
        let clear = roots(q, ray(4.0 * tol.k() * tol.eps()), 1.0, 1.0);
        let WallRoots::Two([t0, t1]) = clear else {
            panic!("a drift of 4Kε over the run has roots: {clear:?}");
        };
        assert!(
            t0 < -1.0 && t1.abs() < 1e-6,
            "one root is the ray's start and the other lies behind: {t0}, {t1}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod line_spheroid_rows {
    use super::*;
    use geom_core::{Point3, Tol};

    /// **A line near a long spheroid's pole is not called a miss where it
    /// crosses, nor a crossing where it misses**, from a band off it to ten
    /// thousand: between the two it may touch or refuse, its image's depth
    /// being the lesser.
    ///
    /// Mutant: a depth in the band read as a miss.
    #[test]
    fn a_line_by_a_spheroids_pole_is_read_on_its_side_or_refused() {
        let (tol, band) = (Tol::witness(), Band::linear(Tol::witness()).unwrap());
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let long = (frame, geom::SpheroidRadii::fixture(1.0, 100.0, tol));
        let (mut crossed, mut missed, mut refused) = (0, 0, 0);
        for step in 0..=80 {
            let off = tol.eps() * 10f64.powf(f64::from(step) / 20.0);
            for side in [1.0, -1.0] {
                let line = geom::Line {
                    origin: Point3::new(0.0, 0.0, 100.0 + side * off),
                    dir: geom_core::UnitVec3::exact_x(),
                };
                match line_spheroid_roots(line, long, band) {
                    Ok(WallRoots::Two(_)) => {
                        assert!(side < 0.0, "{off} off reads a crossing");
                        crossed += 1;
                    }
                    Ok(WallRoots::Miss) => {
                        assert!(side > 0.0, "{off} deep reads a miss");
                        missed += 1;
                    }
                    Ok(_) => {}
                    Err(_) => refused += 1,
                }
            }
        }
        assert!(crossed > 0 && missed > 0 && refused > 0);
    }

    /// **A line's roots near the pole of a long body, wherever it lies**, are
    /// the crossings to the rounding of the body's lesser radius: a height's
    /// rounding, of the greater, is not in them.
    ///
    /// Mutant: the line's image taken in world coordinates, eight times past
    /// the bound.
    #[test]
    fn a_lines_roots_near_a_moved_pole_keep_the_heights_rounding_out() {
        let tol = Tol::witness();
        let band = Band::linear(tol).unwrap();
        let axis = Vec3::new(2.0 / 7.0, 3.0 / 7.0, 6.0 / 7.0);
        let across = Vec3::new(3.0 / 7.0, -6.0 / 7.0, 2.0 / 7.0);
        let frame = geom::Frame::new(Point3::new(3.0, -2.0, 5.0), axis, across);
        let radii = geom::SpheroidRadii::fixture(1.0, 100.0, tol);
        let deep = 1e-4_f64;
        let half = (deep * (2.0 - deep)).sqrt();
        for step in 0..200 {
            let turn = f64::from(step) * 0.031;
            let way = frame.u_ref() * turn.cos() + frame.v_ref() * turn.sin();
            let line = geom::Line {
                origin: frame.origin() + frame.axis() * (100.0 * (1.0 - deep)) - way * 3.0,
                dir: geom_core::UnitVec3::along(way),
            };
            let read = line_spheroid_roots(line, (frame, radii), band);
            let Ok(WallRoots::Two([near, far])) = read else {
                panic!("turned {turn}: {read:?}");
            };
            let off = (0.5 * (far - near) - half).abs();
            assert!(off < 2e-13, "turned {turn}: {off:e} off");
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod line_cone_rows {
    //! **The line × cone root rungs**, each pose read against the cone's
    //! quadric form evaluated at the line's points.

    use super::*;
    use geom_core::{Tol, Vec3};

    fn band() -> Band {
        Band::linear(Tol::witness()).unwrap()
    }

    /// The cone about `+z` from the origin, half-angle `π/4`.
    const APEX: (f64, f64, f64) = (0.0, 0.0, 0.0);

    fn door(
        origin: [f64; 3],
        dir: [f64; 3],
        span: (f64, f64),
    ) -> Result<Result<CircleRoots<f64>, Unsettled>, Indeterminate> {
        let tip = Point3::new(APEX.0, APEX.1, APEX.2);
        let found = line_cone_roots(
            geom::Line {
                origin: Point3::from_array(origin),
                dir: geom::stated_direction(Vec3::from_array(dir)),
            },
            (
                geom::Line {
                    origin: tip,
                    dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
                },
                geom::ConeSlope::fixture(1.0),
            ),
            span,
            band(),
        )?;
        Ok(found.map(ConeRoots::edge))
    }

    fn roots(
        origin: [f64; 3],
        dir: [f64; 3],
        span: (f64, f64),
    ) -> Result<CircleRoots<f64>, Unsettled> {
        door(origin, dir, span).unwrap()
    }

    /// **A stated segment `origin + dir·t` over `span`, on its unit
    /// direction**: the same points, its span in metres, and the
    /// direction's length, the factor a root's metres are read back by.
    fn unit_segment(dir: [f64; 3], span: (f64, f64)) -> ([f64; 3], (f64, f64), f64) {
        let len = Vec3::from_array(dir).norm();
        (dir.map(|x| x / len), (span.0 * len, span.1 * len), len)
    }

    /// `ρ² − h²` at `origin + dir·t`: the quadric form of the cone.
    fn form(origin: [f64; 3], dir: [f64; 3], t: f64) -> f64 {
        let p: Vec<f64> = (0..3).map(|i| origin[i] + dir[i] * t).collect();
        p[0].powi(2) + p[1].powi(2) - p[2].powi(2)
    }

    /// **Two crossings, one on each nappe**: a line square to the axis
    /// beside it crosses one nappe twice; a line steeper than a
    /// generator, beside the apex, crosses each nappe once. Each root is
    /// a zero of the quadric form to the scalar's resolution, the two on
    /// opposite sides of the apex in the second pose.
    #[test]
    fn crossings_are_zeros_of_the_quadric_form() {
        for (label, origin, dir, nappes) in [
            (
                "square to the axis",
                [-2.0, 0.3, 1.0],
                [1.0, 0.0, 0.0],
                false,
            ),
            (
                "steep beside the apex",
                [0.2, 0.0, -1.0],
                [0.0, 0.6, 0.8],
                true,
            ),
        ] {
            let Ok(CircleRoots::Certified(found)) = roots(origin, dir, (0.0, 4.0)) else {
                panic!(
                    "{label}: two roots, got {:?}",
                    roots(origin, dir, (0.0, 4.0))
                );
            };
            let thetas: [_; 2] = found.roots().try_into().unwrap();
            for &t in &thetas {
                let f = form(origin, dir, t);
                assert!(f.abs() < 1e-14, "{label}: the form is {f} at the root {t}");
            }
            let heights: Vec<f64> = thetas.iter().map(|t| origin[2] + dir[2] * t).collect();
            assert_eq!(
                heights[0].signum() != heights[1].signum(),
                nappes,
                "{label}: the roots' heights {heights:?}"
            );
        }
    }

    /// **A miss, a graze and a ruling.** A line outside the cone that
    /// keeps clear of it is a `Miss`. A line tangent to the cone along a
    /// generator's tangent plane, moved off by a fraction of the zero
    /// band, is not a miss and not two roots: a tangency. A generator
    /// degenerates the quadratic, and the lane does not answer.
    #[test]
    fn a_miss_a_graze_and_a_ruling() {
        let b = band();
        assert!(
            matches!(
                roots([-2.0, 3.0, 1.0], [1.0, 0.0, 0.0], (0.0, 4.0)),
                Ok(CircleRoots::Miss)
            ),
            "a line 3 m off the axis at height 1 misses"
        );
        // Along `x` at `y = 1`, height 1: tangent to the cone's circle of
        // radius 1 there, at `(0, 1, 1)`.
        let graze = roots(
            [-2.0, 1.0 + 0.1 * b.zero(), 1.0],
            [1.0, 0.0, 0.0],
            (0.0, 4.0),
        );
        assert!(
            matches!(graze, Err(Unsettled::Tangency)),
            "a graze within the band, got {graze:?}"
        );
        let s = core::f64::consts::FRAC_1_SQRT_2;
        let ruling = roots([0.5, 0.0, 0.5], [s, 0.0, s], (0.0, 2.0));
        assert!(
            matches!(ruling, Err(Unsettled::Degenerate)),
            "a generator, got {ruling:?}"
        );
    }

    /// **A line a micrometre off the cone, a centiradian off its
    /// generator, is decided**: in the tangent plane at `(1, 0, 1)`,
    /// turned `0.01` rad off the generator there and moved `10⁻⁶` m off
    /// the cone along its normal, it misses outward and crosses twice
    /// inward, read over four metres about its closest approach to the
    /// apex. Its discriminant is about `|A|` times the depth it reaches,
    /// `|A| ≈ 5·10⁻⁵` here, so a depth that did not divide by `|A|` would
    /// read both in the zero band and decide neither.
    #[test]
    fn a_line_near_a_generator_and_just_off_the_cone_is_decided() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let s = core::f64::consts::FRAC_1_SQRT_2;
        let (g, n) = (Vec3::new(s, 0.0, s), Vec3::new(s, 0.0, -s));
        let dir = g * 0.01f64.cos() + Vec3::new(0.0, 1.0, 0.0) * 0.01f64.sin();
        let cone = (
            geom::Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
            },
            geom::ConeSlope::fixture(1.0),
        );
        for (label, off, two) in [("outward", 1e-6, false), ("inward", -1e-6, true)] {
            let line = geom::Line {
                origin: Point3::new(1.0, 0.0, 1.0) + n * off,
                dir: geom::stated_direction(dir),
            };
            let near = line.param(cone.0.origin);
            let got = line_cone_roots(line, cone, (near - 2.0, near + 2.0), band);
            assert!(
                if two {
                    matches!(got, Ok(Ok(ConeRoots::Two(..))))
                } else {
                    matches!(got, Ok(Ok(ConeRoots::Miss)))
                },
                "{label}: got {got:?}"
            );
        }
    }

    /// A line from its coordinates' bits, as the pinned poses below
    /// were drawn.
    fn bits_line(q: [u64; 3], d: [u64; 3]) -> geom::Line<f64> {
        geom::Line {
            origin: Point3::from_array(q.map(f64::from_bits)),
            dir: geom::stated_direction(Vec3::from_array(d.map(f64::from_bits))),
        }
    }

    /// The cone about `+z` from the origin, half-angle `alpha`.
    fn upright(alpha: f64) -> (geom::Line<f64>, geom::ConeSlope<f64>) {
        (
            geom::Line {
                origin: Point3::new(0.0, 0.0, 0.0),
                dir: geom::stated_direction(Vec3::new(0.0, 0.0, 1.0)),
            },
            geom::ConeSlope::fixture_half_angle(alpha),
        )
    }

    /// **A line past the rounding reach of a cone's apex is not read**, by a
    /// ray's reader and an edge's alike: a wall of 1 m radius at the run, its
    /// half-angle 1e-7, whose apex stands 10,000 km off, against a line across it
    /// and one that stands 1 m clear. The wall whose apex stands 1,000 km off is
    /// read.
    /// Mutant, red: the question dropped from either reader.
    #[test]
    fn a_line_past_the_reach_of_the_apex_is_a_kernel_limit() {
        use crate::curve_face::cross::{CrossWhy, cross};
        use crate::curve_face::pose::PoseRefusal;
        let band = Band::new(1e-9, 1e-8).unwrap();
        for (half_angle, read) in [(1e-6, true), (1e-7, false)] {
            let (cone, slope) = upright(half_angle);
            let height = 1.0 / slope.get();
            let surface = geom::Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(
                    cone.origin,
                    Vec3::new(0.0, 0.0, 1.0),
                    Vec3::new(1.0, 0.0, 0.0),
                ),
                slope,
            ));
            for across in [0.0, 2.0] {
                let line = bits_line(
                    [-3.0_f64, across, height].map(f64::to_bits),
                    [1.0_f64, 0.0, 0.0].map(f64::to_bits),
                );
                let ray = line_cone_roots(line, (cone, slope), (0.0, 6.0), band);
                let carrier = geom::Curve3::Line(line);
                let span = crate::curve_pair::Span::new(&carrier, (0.0, 6.0));
                let edge = cross(&span, &surface, band);
                if read {
                    assert!(matches!(ray, Ok(Ok(_))), "{across}: {ray:?}");
                    assert!(edge.is_ok(), "{across}: {edge:?}");
                } else {
                    assert!(
                        matches!(ray, Ok(Err(Unsettled::KernelLimit))),
                        "{across}: {ray:?}"
                    );
                    assert!(
                        matches!(
                            &edge,
                            Err(u) if !u.windows.is_empty() && u.windows.iter().all(|w| matches!(w.why, CrossWhy::Pose(PoseRefusal::KernelLimit(_))))
                        ),
                        "{across}: {edge:?}"
                    );
                }
            }
        }
    }

    /// How far `p` stands off the cone of `half_angle` about `+z` from the
    /// origin, outside it positive.
    fn stands_off(p: Point3<f64>, half_angle: f64) -> f64 {
        let (sin, cos) = half_angle.sin_cos();
        p.x.hypot(p.y) * cos - p.z.abs() * sin
    }

    /// **A root beside a narrow cone is the exact one to rounding.** A line
    /// beside a cone of half-angle 0.3, crossing it twice within a metre and a
    /// half, read over its two metres, against its exact roots (by exact
    /// rational arithmetic on these bits and a 140-digit `cos²α`). Each crosses
    /// the wall at a shallow slope, so a root is judged by its distance off the
    /// wall, and along the line by that over the slope there.
    #[test]
    fn a_root_beside_a_narrow_cone_is_the_exact_one() {
        let line = bits_line(
            [
                0x3fb6_3402_4573_0020,
                0x3f96_1fbd_3d6f_348c,
                0x3fd2_58a7_c1fd_c17c,
            ],
            [
                0x3fd1_5f62_e73e_a71e,
                0x3fbe_0897_9795_168f,
                0x3fee_919f_b7dc_4306,
            ],
        );
        let band = Band::new(1e-9, 1e-8).unwrap();
        let got = line_cone_roots(line, upright(0.3), (0.0, 2.0), band);
        let Ok(Ok(ConeRoots::Two(ts))) = got else {
            panic!("two crossings, got {got:?}");
        };
        let exact = [0x3fef_8c31_efd1_e9e2_u64, 0x3ff0_3a89_fb06_8e3c].map(f64::from_bits);
        let mut ts = ts;
        ts.sort_by(f64::total_cmp);
        // A few spacings of the radius there, under a third of a metre.
        let rounding = 2e-16;
        for (t, x) in ts.into_iter().zip(exact) {
            let off = |t: f64| stands_off(line.at(t), 0.3);
            let slope = ((off(x + 1e-4) - off(x - 1e-4)) / 2e-4).abs();
            assert!(
                off(t).abs() <= rounding && (t - x).abs() <= rounding / slope,
                "the root {t} stands {:e} off the wall, and {:e} along it, of slope {slope:e}, \
                 from the exact {x}",
                off(t),
                (t - x).abs()
            );
        }
    }

    /// The roots on the run of the line from `near` to `on` against the cone of
    /// `half_angle`, by how many `eps` each stands off the wall; `None` where
    /// two are not answered.
    fn off_the_wall(
        (near, on): (Point3<f64>, Point3<f64>),
        (lo, over): (f64, f64),
        half_angle: f64,
        eps: f64,
    ) -> Option<Vec<f64>> {
        let band = Band::new(eps, 10.0 * eps).unwrap();
        let line = geom::Line {
            origin: near,
            dir: geom_core::UnitVec3::along(on - near),
        };
        let run = (lo, over * (on - near).norm());
        let Ok(Ok(ConeRoots::Two(ts))) = line_cone_roots(line, upright(half_angle), run, band)
        else {
            return None;
        };
        let on_run = ts.into_iter().filter(|t| (run.0..run.1).contains(t));
        Some(
            on_run
                .map(|t| stands_off(line.at(t), half_angle) / eps)
                .collect(),
        )
    }

    /// None of `read` stands over one ε off, and `least` or more are answered.
    fn all_on_the_wall(read: &[(String, Vec<f64>)], least: usize) {
        assert!(
            read.len() >= least,
            "the lines are answered: {}",
            read.len()
        );
        let off: Vec<_> = read
            .iter()
            .filter(|(_, off)| off.iter().any(|by| by.abs() > 1.0))
            .collect();
        assert!(
            off.is_empty(),
            "{} of {} lines have a root off the wall, by this many ε: {off:?}",
            off.len(),
            read.len()
        );
    }

    /// **A root stands on the cone however far off the line's other root is.**
    /// A line that passes `200ε` from a cone's apex and meets the wall again up
    /// to a kilometre on, so that it runs nearly along a generator, over its
    /// whole run: each root answered stands within ε of the wall, by the
    /// residual formed there from the apex, whose own rounding is under a tenth
    /// of the least ε. Red at the least ε where the quadratic is formed by the
    /// vertex, halfway to the far root, and each root read again once.
    #[test]
    fn a_root_beside_the_apex_stands_on_the_cone_however_far_the_other_is() {
        for eps in [1e-9, 1.37e-12] {
            let mut read = Vec::new();
            for half_angle in [0.3_f64, 0.8, 0.91, 1.2] {
                let (sin, cos) = half_angle.sin_cos();
                for far in [30.0, 100.0, 300.0, 1000.0] {
                    for turn in 0..12 {
                        let (up, out) = (f64::from(turn) * 0.5).sin_cos();
                        let near = Point3::new(0.8 * out, 0.6, 0.8 * up);
                        let near = Point3::origin() + (near - Point3::origin()) * (200.0 * eps);
                        let on = Point3::new(far * sin, 0.0, far * cos);
                        let off = off_the_wall((near, on), (-1e4 * eps, 1.2), half_angle, eps);
                        read.extend(off.map(|off| (format!("{half_angle} {far} {turn}"), off)));
                    }
                }
            }
            all_on_the_wall(&read, 60);
        }
    }

    /// **A root on a narrow cone stands on it, however far off its apex is.** A
    /// line across a cone of a half-angle down to 1e-5, 30 m and more from its
    /// apex, at the least ε. Read from the run's nearest point to the apex alone,
    /// it is off the wall by a rounding of that distance squared over the
    /// wall's radius, and more than ε: red where no root is read again at its
    /// own place.
    #[test]
    fn a_root_on_a_narrow_cone_stands_on_it_however_far_its_apex_is() {
        let eps = 1.37e-12;
        let mut read = Vec::new();
        for half_angle in [1e-5_f64, 1e-4, 1e-3] {
            let (sin, cos) = half_angle.sin_cos();
            for far in [30.0, 100.0, 300.0] {
                for turn in 0..12 {
                    let (up, out) = (f64::from(turn) * 0.25).sin_cos();
                    let on = Point3::new(far * sin, 0.0, far * cos);
                    let back = Vec3::new(-0.9 * out, 0.1, -up) * (0.4 * far);
                    let off = off_the_wall((on + back, on), (0.0, 1.5), half_angle, eps);
                    read.extend(off.map(|off| (format!("{half_angle} {far} {turn}"), off)));
                }
            }
        }
        all_on_the_wall(&read, 60);
    }

    /// **The depth is a distance whatever the wall's radius is.** A chord that
    /// reaches a hundred ε inside a wall of a tenth of a millimetre's radius is
    /// two roots, and one that reaches a tenth of ε inside a wall of 100 m's
    /// touches it. Red where the discriminant is divided by `|A|` alone: the
    /// quadratic is the distance times the wall's diameter, which reads the
    /// first in the zero band and the second as two roots.
    #[test]
    fn the_depth_of_a_chord_is_a_distance_on_a_wall_of_any_radius() {
        let eps = 1e-9;
        let band = Band::new(eps, 10.0 * eps).unwrap();
        // The cone of half-angle π/4, whose radius is the height.
        for (radius, deep, two) in [(1e-4, 100.0 * eps, true), (100.0, 0.1 * eps, false)] {
            let half = (2.0 * radius * deep * core::f64::consts::SQRT_2).sqrt();
            let line = geom::Line {
                origin: Point3::new(0.0, radius - deep * core::f64::consts::SQRT_2, radius),
                dir: geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
            };
            let run = (-3.0 * half, 3.0 * half);
            let got = line_cone_roots(line, upright(core::f64::consts::FRAC_PI_4), run, band);
            assert!(
                if two {
                    matches!(got, Ok(Ok(ConeRoots::Two(_))))
                } else {
                    matches!(got, Ok(Err(Unsettled::Tangency)))
                },
                "{deep:e} inside a radius of {radius}: {got:?}"
            );
        }
    }

    /// **An edge through the apex has its one double root there**, as one
    /// passing within the band of it: the cone's form is homogeneous about
    /// the apex, so the caller places the root on the face's apex vertex.
    /// The apex rung reads the edge's segment, not its line: a segment
    /// ending half a metre short of the apex is not read there, and misses
    /// the cone, as its line stands outside it everywhere else. A line
    /// through the band of the apex whose
    /// roots spread past the band along it, or into the band's gap,
    /// refuses [`Unsettled::AtApex`] at the foot (the spread rung).
    #[test]
    fn an_edge_through_the_apex_has_its_double_root_there() {
        let b = band();
        for (label, origin) in [
            ("through the apex", [-1.0, 0.0, 0.3]),
            // Its roots' spread about the foot ([`apex_root_spread`])
            // is a small multiple of `δ`: in the band.
            ("in band of the apex", [-1.0, 0.05 * b.zero(), 0.3]),
        ] {
            let (dir, span, len) = unit_segment([1.0, 0.0, -0.3], (0.0, 2.0));
            let got = roots(origin, dir, span);
            let Ok(CircleRoots::Certified(found)) = got else {
                panic!("{label}: got {got:?}");
            };
            assert!(
                found.roots().len() == 2 && found.roots().iter().all(|t| (t - len).abs() < 1e-6),
                "{label}: a double root at the apex, got {found:?}"
            );
        }
        let (dir, span, _) = unit_segment([1.0, 0.0, -0.3], (0.0, 0.5));
        let short = roots([-1.0, 0.0, 0.3], dir, span);
        assert!(
            matches!(short, Ok(CircleRoots::Miss)),
            "a segment ending half a metre short of the apex, got {short:?}"
        );
        // The foot's spread rung refuses, as the end's does: a line beside
        // a generator passing in band of the apex has its roots spread
        // far along it (its spread past the band), and one whose spread
        // lies in the band's gap (about `2.3e-9` at the witness band) is
        // the apex's, refused typed, never escalated. Neither is placed
        // at the foot.
        for (label, origin, dir) in [
            (
                "beside a generator",
                [-1.0, 0.5 * b.zero(), -1.001],
                [1.0, 0.0, 1.001],
            ),
            (
                "its spread in the gap",
                [-1.0, 0.5 * b.zero(), -1.05],
                [1.0, 0.0, 1.05],
            ),
        ] {
            let (dir, span, _) = unit_segment(dir, (0.0, 2.0));
            let got = roots(origin, dir, span);
            assert!(
                matches!(got, Err(Unsettled::AtApex)),
                "through the apex, {label}: got {got:?}"
            );
        }
    }

    /// **An edge ending at the apex meets it at that end alone**: its one
    /// root is a double one there, at either end, at the apex or within a
    /// twentieth of the zero band of it. A ruling ending there is
    /// degenerate (the lead rung), and an end in the band whose roots can
    /// spread past it along the edge refuses at the apex (the spread rung):
    /// a line within a milliradian of a generator, half a zero band off.
    #[test]
    fn an_edge_ending_at_the_apex_has_its_double_root_at_that_end() {
        let b = band();
        for (label, origin, span, end) in [
            ("ending at the apex", [-1.0, 0.0, 0.3], (0.0, 1.0), 1.0),
            ("starting at the apex", [-1.0, 0.0, 0.3], (1.0, 2.0), 1.0),
            (
                "ending in band of it",
                [-1.0, 0.05 * b.zero(), 0.3],
                (0.0, 1.0),
                1.0,
            ),
        ] {
            let (dir, span, len) = unit_segment([1.0, 0.0, -0.3], span);
            let got = roots(origin, dir, span);
            let Ok(CircleRoots::Certified(found)) = got else {
                panic!("{label}: got {got:?}");
            };
            assert!(
                found.roots().len() == 2 && found.roots().iter().all(|&t| t == end * len),
                "{label}: a double root at the end, got {found:?}"
            );
        }
        let (dir, span, _) = unit_segment([1.0, 0.0, 1.0], (0.0, 1.0));
        let ruling = roots([-1.0, 0.0, -1.0], dir, span);
        assert!(
            matches!(ruling, Err(Unsettled::Degenerate)),
            "a ruling ending at the apex, got {ruling:?}"
        );
        let (dir, span, _) = unit_segment([1.0, 0.0, 1.001], (0.0, 1.0));
        let steep = roots([-1.0, 0.5 * b.zero(), -1.001], dir, span);
        assert!(
            matches!(steep, Err(Unsettled::AtApex)),
            "a line beside a generator ending in band of the apex, got {steep:?}"
        );
        // Its spread in the band's gap (about `2.3e-9` at the witness
        // band): the apex's, refused typed, never escalated.
        let (dir, span, _) = unit_segment([1.0, 0.0, 1.05], (0.0, 1.0));
        let gap = roots([-1.0, 0.5 * b.zero(), -1.05], dir, span);
        assert!(
            matches!(gap, Err(Unsettled::AtApex)),
            "a spread in the escalation band, got {gap:?}"
        );
        // Along the axis the spread is the line's offset itself: half a
        // zero band off, the end is the apex's.
        let axial = roots([0.5 * b.zero(), 0.0, -1.0], [0.0, 0.0, 1.0], (0.0, 1.0));
        let Ok(CircleRoots::Certified(found)) = axial else {
            panic!("an axial line ending half a band off the apex, got {axial:?}");
        };
        assert!(found.roots().iter().all(|&t| t == 1.0), "{found:?}");
    }

    /// **Each root is placed along the edge**,
    /// against an independent oracle: the double cone's residual
    /// `ρ cos α − |h| sin α`, read from each point of the line and
    /// bisected where it changes sign. The poses are steep lines beside
    /// the apex — an edge along the axis, `δ` off it — on a narrow, a
    /// right and a wide cone at a millimetre, a metre and a kilometre, at
    /// each of the three ε rows. A root on a shallow crossing can lie on
    /// the cone and still be far along the edge from the true one, so the
    /// row reads the root's PLACE, never its distance from the cone:
    ///
    /// - a certified pair has exactly the oracle's crossings in a window
    ///   one span wide either side of the edge;
    /// - each lies within the zero band, along the edge, of the oracle's,
    ///   or past the span by at least its distance from it (the rung's
    ///   contract for a root outside the span), widened only by the
    ///   oracle's own resolution;
    /// - a `Miss` has no crossing in the window.
    ///
    /// Without the rung, a narrow cone at a kilometre places roots up to
    /// two micrometres off at ε 1e-9.
    #[test]
    fn roots_beside_the_apex_are_placed_along_the_edge() {
        use crate::curve_face::conic_oracle::crossings;
        let axis = Vec3::new(0.0, 0.6, 0.8);
        let (u, _) = axis.orthonormal_basis();
        let (mut certified, mut judged) = (0, 0);
        for eps in [1e-6, 1e-9, 1e-12] {
            let band = Band::new(eps, 10.0 * eps).unwrap();
            for alpha in [0.01f64, 0.785, 1.5] {
                for scale in [1e-3, 1.0, 1e3] {
                    let apex = Point3::new(0.2 * scale, 0.1 * scale, -0.3 * scale);
                    for p in 0..30 {
                        let delta = scale * 10f64.powf(-15.0 + 0.5 * f64::from(p));
                        let origin = apex + u * delta - axis * scale;
                        let span = (0.0, 2.0 * scale);
                        let label = format!("ε {eps}, α {alpha}, scale {scale}, δ {delta:e}");
                        let res = |t: f64| {
                            let q = origin + axis * t - apex;
                            let h = q.dot(axis);
                            (q - axis * h).norm() * alpha.cos() - h.abs() * alpha.sin()
                        };
                        let length = span.1 - span.0;
                        let window = (span.0 - length, span.1 + length);
                        let inside = |t: &f64| {
                            *t > window.0 + 1e-3 * length && *t < window.1 - 1e-3 * length
                        };
                        let truth: Vec<f64> = crossings(res, window.0, window.1)
                            .into_iter()
                            .filter(inside)
                            .collect();
                        match line_cone_roots(
                            geom::Line {
                                origin,
                                dir: geom::stated_direction(axis),
                            },
                            (
                                geom::Line {
                                    origin: apex,
                                    dir: geom::stated_direction(axis),
                                },
                                geom::ConeSlope::fixture_half_angle(alpha),
                            ),
                            span,
                            band,
                        )
                        .map(|found| found.map(ConeRoots::edge))
                        {
                            Ok(Ok(CircleRoots::Certified(found))) => {
                                let (count, thetas) = (found.count(), found.roots());
                                certified += 1;
                                let mut got: Vec<f64> =
                                    thetas[..count].iter().copied().filter(inside).collect();
                                // The door answers them unordered.
                                got.sort_by(f64::total_cmp);
                                assert_eq!(
                                    got.len(),
                                    truth.len(),
                                    "{label}: {got:?} vs the oracle's {truth:?}"
                                );
                                for (g, t) in got.iter().zip(&truth) {
                                    // The oracle's own resolution: its
                                    // reading's rounding over its slope.
                                    let step = 1e-6 * scale;
                                    let slope = (res(t + step) - res(t - step)) / (2.0 * step);
                                    let resolved =
                                        8.0 * f64::EPSILON * (scale + t.abs()) / slope.abs();
                                    let outside = (span.0 - g).max(g - span.1).max(0.0);
                                    let off = (g - t).abs();
                                    judged += 1;
                                    assert!(
                                        off <= eps + outside + resolved,
                                        "{label}: the root {g} lies {off:e} along the edge from \
                                         the oracle's {t} ({resolved:e} unresolved)"
                                    );
                                }
                            }
                            Ok(Ok(CircleRoots::Miss)) => {
                                assert!(truth.is_empty(), "{label}: a Miss, but {truth:?}");
                            }
                            Ok(_) | Err(_) => {}
                        }
                    }
                }
            }
        }
        assert!(
            certified > 50 && judged > 100,
            "the row reaches the rung: {certified} certified pairs, {judged} roots judged"
        );
    }

    /// **The lead is levered at the run's reach from the apex's foot**,
    /// where the line passes nearest to the apex, not at the run's length. A line a
    /// tenth of a millimetre off the apex, so that a metre on it stands off
    /// the cone by less than the band's edge and is not read clear of it,
    /// tilted `δ = 0.8·10⁻⁹` off a generator of the right cone in its own
    /// plane, so its lead `A/|d|²` is about `δ`.
    /// Read over two metres about its foot, the run reaches a metre from
    /// it and the lead reads `δ·1` in the zero band of `(10⁻⁹, 10⁻⁸)`: a
    /// line parallel to a generator, which the method does not answer.
    /// The run's length, its diameter and its chord alike, would read
    /// `δ·2` in band, and the reach from an end of it would too. Over the
    /// same two metres from the foot on, the reach is the whole run and
    /// the lead is in band: half the run is not the arm either.
    #[test]
    fn the_cone_lead_is_levered_at_the_runs_reach_from_the_apexs_foot() {
        let band = Band::new(1e-9, 1e-8).unwrap();
        let theta = core::f64::consts::FRAC_PI_4 - 0.8e-9;
        let line = geom::Line {
            origin: Point3::new(0.0, 1e-4, 0.0),
            dir: geom::stated_direction(Vec3::new(theta.sin(), 0.0, theta.cos())),
        };
        let cone = upright(core::f64::consts::FRAC_PI_4);
        let foot = line.param(cone.0.origin);
        let about = line_cone_roots(line, cone, (foot - 1.0, foot + 1.0), band);
        assert!(
            matches!(about, Ok(Err(Unsettled::Degenerate))),
            "about the foot the lead reads Zero at the reach 1: got {about:?}"
        );
        let from = line_cone_roots(line, cone, (foot, foot + 2.0), band);
        assert!(
            from.is_err(),
            "from the foot on the lead reads in band at the reach 2: got {from:?}"
        );
    }
}

/// **Poses the line × quadric rows share**, here and in `topo`'s.
#[cfg(any(test, feature = "test-support"))]
#[doc(hidden)]
pub mod fixtures {
    use geom_core::{Point3, Vec3};

    /// A unit ring's tube `10⁻⁴` thick: a hundred tolerances at
    /// `ε = 10⁻⁶`, where a line through it reads its quartic's count in
    /// the band ([`oblique_through_the_tube`]).
    pub const THIN_TUBE: (f64, f64) = (1.0, 1e-4);

    /// The torus of major radius `rr` and minor radius `rm` about `+y`,
    /// centred on the origin.
    #[must_use]
    #[expect(
        clippy::disallowed_methods,
        reason = "a test fixture states its frame raw (clippy.toml, the frame mints)"
    )]
    pub fn torus_about_y(rr: f64, rm: f64, tol: geom_core::Tol) -> geom::Surface<f64> {
        geom::Surface::Torus {
            frame: geom::Frame::new(
                Point3::new(0.0, 0.0, 0.0),
                Vec3::new(0.0, 1.0, 0.0),
                Vec3::new(1.0, 0.0, 0.0),
            ),
            ring: geom::RingTorus::fixture(rr, rm, tol),
        }
    }

    /// A generic oblique line through [`torus_about_y`]'s tube near
    /// azimuth 0, with a unit direction and a nonzero odd coefficient
    /// (`e ≠ 0`, `n ≠ 0`): the quartic's cube-root branch.
    #[must_use]
    pub fn oblique_through_the_tube(rr: f64, rm: f64) -> geom::Line<f64> {
        geom::Line {
            origin: Point3::new(rr + 3.0 * rm, 2.0 * rm, -0.7 * rm),
            dir: geom_core::UnitVec3::along(Vec3::new(-0.8, -0.33, 0.31)),
        }
    }
}

#[cfg(test)]
#[allow(clippy::panic)]
mod door_rows {
    //! [`line_quadric_roots`] names the arm that refused.

    use super::fixtures::{THIN_TUBE, oblique_through_the_tube, torus_about_y};
    use super::*;

    /// **A line through a thin tube escalates as the torus arm**
    /// ([`THIN_TUBE`]): the door's refusal is the torus arm's, under one
    /// of the quartic's own rows.
    #[test]
    fn a_line_through_a_thin_tube_escalates_as_the_torus_arm() {
        let (rr, rm) = THIN_TUBE;
        let band = Band::new(1e-6, 1e-5).unwrap_or_else(|e| panic!("the band: {e:?}"));
        let got = line_quadric_roots(
            oblique_through_the_tube(rr, rm),
            (-1.0, 1.0),
            &torus_about_y(rr, rm, geom_core::Tol::witness()),
            band,
        );
        let Err(LineQuadricRefusal::Torus(DoorRefusal::Escalated(diag))) = got else {
            panic!("the torus arm escalates: {got:?}");
        };
        assert!(
            matches!(
                diag.decided(),
                Some(
                    LineQuadricRead::TorusDisc
                        | LineQuadricRead::TorusShape
                        | LineQuadricRead::TorusDepth
                        | LineQuadricRead::TorusOdd
                        | LineQuadricRead::TorusSplit
                        | LineQuadricRead::TorusSplitLead
                )
            ),
            "named by the quartic's rows: {diag:?}"
        );
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod nearest_rows {
    //! **The quadratic about a line's closest approach**: its middle
    //! coefficient is zero by construction where the approach is inside
    //! the run, at every scalar, and is what it is where the run holds
    //! the approach back.

    use super::*;

    /// The run `(−span, span)` either side of the start.
    fn run<T: Real>(span: T) -> (T, T) {
        (T::zero() - span, span)
    }
    use geom_core::sym::{ParamSymbol, with_session};
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real, Sym, SymBudget};

    /// A wall of radius 1.2 mm about the `z` axis, and a ray tilted 10°
    /// off it whose start moves with one box parameter `u ∈ [−1, 1]`,
    /// 0.5 mm by 1.2 mm across the box: the shape of a hole's aimed ray
    /// over a parameter box.
    fn boxed<T: Real>(u: T) -> (geom::Line<T>, (geom::Line<T>, T)) {
        let lift = |x: f64| T::from_f64(x);
        let (tilt, turn) = (10f64.to_radians(), 200f64.to_radians());
        let d = Vec3::new(tilt.sin() * turn.cos(), tilt.sin() * turn.sin(), tilt.cos());
        let q = Point3::new(
            lift(-2.26e-4) + lift(2.5e-4) * u,
            lift(-5.83e-4) + lift(6.0e-4) * u,
            lift(0.0),
        );
        let ray = geom::Line {
            origin: q,
            dir: geom_core::UnitVec3::along(d.map(lift)),
        };
        let wall = geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0).map(lift),
            dir: geom_core::UnitVec3::exact_z(),
        };
        (ray, (wall, lift(1.2e-3)))
    }

    /// **About its closest approach inside the run, the wall's `b` is
    /// zero over the box**, at `Interval` and at `Sym<Interval>` as at
    /// `f64`: the box enters the moved offset twice (directly and through
    /// the shift), and the two cancel exactly in `b` at every point.
    #[test]
    fn the_nearest_points_b_is_zero_over_the_box() {
        let span = 0.1;
        let point = wall_quadratic(boxed(0.0).0, boxed(0.0).1, run(span));
        let over = |u: Interval| {
            let (ray, wall) = boxed(u);
            wall_quadratic(ray, wall, run(Interval::from_f64(span))).coeffs[1]
        };
        let interval = over(Interval::from_bounds(-1.0, 1.0));
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let (sym, _) = with_session(budget, || {
            let u = Sym::param_over(
                ParamSymbol::new(0xb0),
                Interval::from_bounds(-1.0, 1.0),
                -1.0,
                1.0,
            );
            let (ray, wall) = boxed(u);
            wall_quadratic(ray, wall, run(Sym::from_f64(span))).coeffs[1].value()
        });
        let mut off = Vec::new();
        if point.coeffs[1].abs() > 1e-19 {
            off.push(format!("f64: b = {:e}", point.coeffs[1]));
        }
        for (scalar, b) in [("Interval", interval), ("Sym<Interval>", sym)] {
            if !(b.lo() == 0.0 && b.hi() == 0.0) {
                off.push(format!("{scalar}: b = [{:e}, {:e}]", b.lo(), b.hi()));
            }
        }
        assert!(off.is_empty(), "the nearest point's b: {off:?}");
    }

    /// A ray tilted 10° off the wall's axis in the `xz` plane, passing
    /// 0.12 mm from the axis, whose start the box parameter `u` moves along
    /// `d⊥` by `±1 cm`: every member is the same line, started elsewhere.
    fn along<T: Real>(u: T) -> (geom::Line<T>, (geom::Line<T>, T)) {
        let lift = |x: f64| T::from_f64(x);
        let tilt = 10f64.to_radians();
        let d = Vec3::new(tilt.sin(), 0.0, tilt.cos());
        let ray = geom::Line {
            origin: Point3::new(lift(1e-2) * u, lift(1.2e-4), lift(0.0)),
            dir: geom_core::UnitVec3::along(d.map(lift)),
        };
        let wall = geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0).map(lift),
            dir: geom_core::UnitVec3::exact_z(),
        };
        (ray, (wall, lift(1.2e-3)))
    }

    /// **About its closest approach inside the run, the wall's `c` is the
    /// line's distance from the axis, squared, less the radius's, over the
    /// box**, at `Interval` and at `Sym<Interval>`: a start moved along
    /// `d⊥` moves the shift and not the moved offset, which counts the
    /// start twice (directly and through the shift) and read `±4·10⁻⁴`
    /// against a `c` of `−1.4·10⁻⁶`.
    #[test]
    fn the_nearest_points_c_is_the_lines_distance_over_the_box() {
        let span = 0.1;
        let want = 1.2e-4f64.powi(2) - 1.2e-3f64.powi(2);
        let point = wall_quadratic(along(0.0).0, along(0.0).1, run(span));
        let interval = {
            let (ray, wall) = along(Interval::from_bounds(-1.0, 1.0));
            wall_quadratic(ray, wall, run(Interval::from_f64(span))).coeffs[2]
        };
        let budget = SymBudget {
            max_terms: 64,
            max_degree: 8,
        };
        let (sym, _) = with_session(budget, || {
            let u = Sym::param_over(
                ParamSymbol::new(0xb1),
                Interval::from_bounds(-1.0, 1.0),
                -1.0,
                1.0,
            );
            let (ray, wall) = along(u);
            wall_quadratic(ray, wall, run(Sym::from_f64(span))).coeffs[2].value()
        });
        let mut off = Vec::new();
        let near = 1e-9 * want.abs();
        if (point.coeffs[2] - want).abs() > near {
            off.push(format!("f64: c = {:e} against {want:e}", point.coeffs[2]));
        }
        for (scalar, c) in [("Interval", interval), ("Sym<Interval>", sym)] {
            if !(c.lo() <= want && want <= c.hi() && c.hi() - c.lo() <= near) {
                off.push(format!("{scalar}: c = [{:e}, {:e}]", c.lo(), c.hi()));
            }
        }
        assert!(
            off.is_empty(),
            "the nearest point's c against {want:e}: {off:?}"
        );
    }

    /// **Where the run holds the approach back, `b` is the residual's
    /// slope at the run's end**, `(w₀⊥ + d⊥·shift)·d⊥` with the shift at
    /// that end, at `f64` and inside the box's enclosure at every point
    /// sampled.
    #[test]
    fn a_clamped_approachs_b_and_c_are_the_moved_offsets() {
        let span = 1e-4;
        let enclosure = {
            let (ray, wall) = boxed(Interval::from_bounds(-1.0, 1.0));
            wall_quadratic(ray, wall, run(Interval::from_f64(span)))
        };
        let mut off = Vec::new();
        for i in 0..=8 {
            let u = -1.0 + f64::from(i) / 4.0;
            let (ray, (wall, radius)) = boxed(u);
            let got = wall_quadratic(ray, (wall, radius), run(span));
            let w0p = wall.offset(ray.origin);
            let axis = wall.dir.get();
            let dp = ray.dir.get() - axis * ray.dir.get().dot(axis);
            let free = -w0p.dot(dp) / dp.norm_squared();
            let held = free.clamp(-span, span);
            let want = (w0p + dp * held).dot(dp);
            let square = (w0p + dp * held).norm_squared() - radius.powi(2);
            if (got.coeffs[2] - square).abs() > 1e-18 {
                off.push(format!("u = {u}: c {:e} against {square:e}", got.coeffs[2]));
            }
            if free.abs() <= span {
                off.push(format!("u = {u}: the approach {free:e} is inside the run"));
            }
            if (got.shift - held).abs() > 0.0 || (got.coeffs[1] - want).abs() > 1e-18 {
                off.push(format!(
                    "u = {u}: shift {:e}, b {:e} against {held:e}, {want:e}",
                    got.shift, got.coeffs[1]
                ));
            }
            let b = enclosure.coeffs[1];
            if !(b.lo() <= got.coeffs[1] && got.coeffs[1] <= b.hi()) {
                off.push(format!(
                    "u = {u}: b {:e} outside [{:e}, {:e}]",
                    got.coeffs[1],
                    b.lo(),
                    b.hi()
                ));
            }
        }
        assert!(off.is_empty(), "the clamped approach's b and c: {off:#?}");
    }

    /// **A start the box slides along `d⊥` widens the crossings no more
    /// than the line's own spread does.** A 1.2 mm wall about `z` and a
    /// ray 10° off its axis whose start a box parameter moves ±1 cm
    /// across it, `(−0.05 + 0.01·u, 0, 0)`, over boxes `u ∈ [−h, h]`: the
    /// moved offset's two readings met ([`Moved`]) keep each root's
    /// enclosure within the members' own spread, `0.1152·h`. Read off one
    /// point of the box instead, the start enters the offset at full
    /// width and the widest box refuses its discriminant. Each ceiling is
    /// the width measured on main, where `Moved` landed.
    #[test]
    fn a_start_sliding_across_the_wall_widens_no_root_past_its_spread() {
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let sliding = |u: Interval| {
            let tilt = 10f64.to_radians();
            let d = Vec3::new(tilt.sin(), 0.0, tilt.cos()).map(Interval::from_f64);
            geom::Line {
                origin: Point3::new(
                    Interval::from_f64(-0.05) + Interval::from_f64(0.01) * u,
                    Interval::from_f64(0.0),
                    Interval::from_f64(0.0),
                ),
                dir: geom_core::UnitVec3::along(d),
            }
        };
        let wall = geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0).map(Interval::from_f64),
            dir: geom_core::UnitVec3::exact_z(),
        };
        let mut off = Vec::new();
        for (h, ceiling) in [
            (
                1.0,
                [1.151_754_096_628_738_5e-1, 1.151_754_096_628_738_8e-1],
            ),
            (
                0.1,
                [1.151_754_096_628_848_7e-2, 1.151_754_096_628_848_7e-2],
            ),
            (
                1e-3,
                [1.151_754_096_641_033_4e-4, 1.151_754_096_641_033_4e-4],
            ),
            (
                1e-6,
                [1.151_754_109_307_567_8e-7, 1.151_754_109_307_567_8e-7],
            ),
        ] {
            let got = line_wall_roots(
                sliding(Interval::from_bounds(-h, h)),
                wall,
                Interval::from_f64(1.2e-3),
                Interval::from_f64(2.0),
                band,
            );
            let Ok(WallRoots::Two(ts)) = got else {
                off.push(format!("h {h}: two roots, got {got:?}"));
                continue;
            };
            for (k, (t, c)) in ts.iter().zip(ceiling).enumerate() {
                let width = t.hi() - t.lo();
                if width > c {
                    off.push(format!("h {h}: root {k} is {width:e} wide, past {c:e}"));
                }
            }
        }
        assert!(off.is_empty(), "the sliding start's roots: {off:#?}");
    }

    /// **The wall's crossings of the boxed ray are bounded and hold every
    /// sampled member's**, over `u ∈ [−0.7, 0.7]`: a hole's aimed ray
    /// over a box, at the door. Recomputed from the moved offset, `b`
    /// straddles zero wider than `√disc` here, and both roots spelled `c`
    /// over a cancelling numerator are the whole line.
    #[test]
    fn the_boxed_rays_wall_crossings_are_bounded() {
        let band = geom_core::Band::linear(geom_core::Tol::witness()).unwrap();
        let read = |u: Interval| {
            let (ray, (wall, radius)) = boxed(u);
            line_wall_roots(ray, wall, radius, Interval::from_f64(0.1), band)
        };
        let got = read(Interval::from_bounds(-0.7, 0.7));
        let Ok(WallRoots::Two([t0, t1])) = got else {
            panic!("two crossings over the box: {got:?}");
        };
        println!(
            "t0 [{:e}, {:e}], t1 [{:e}, {:e}]",
            t0.lo(),
            t0.hi(),
            t1.lo(),
            t1.hi()
        );
        let mut off = Vec::new();
        for (k, t) in [t0, t1].iter().enumerate() {
            if !(t.lo().is_finite() && t.hi().is_finite()) {
                off.push(format!("root {k}: [{:e}, {:e}]", t.lo(), t.hi()));
            }
        }
        // Each member's crossings in closed form, `q + d·t` on the circle
        // of radius `r` about the `z` axis: an oracle the door does not
        // share.
        for i in 0..=16 {
            let u = -0.7 + 1.4 * f64::from(i) / 16.0;
            let (ray, (_, radius)) = boxed(u);
            let (q, d) = (ray.origin, ray.dir.get());
            let (a, b, c) = (
                d.x * d.x + d.y * d.y,
                q.x * d.x + q.y * d.y,
                q.x * q.x + q.y * q.y - radius * radius,
            );
            let root = (b * b - a * c).sqrt();
            let want = [(-b - root) / a, (-b + root) / a];
            for (k, (t, w)) in [t0, t1].iter().zip(want).enumerate() {
                let near = 1e-12 * w.abs().max(1e-3);
                if !(t.lo() - near <= w && w <= t.hi() + near) {
                    off.push(format!(
                        "u = {u}: root {k} {w:e} outside [{:e}, {:e}]",
                        t.lo(),
                        t.hi()
                    ));
                }
            }
        }
        assert!(off.is_empty(), "the boxed ray's crossings: {off:#?}");
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod nearest_fuzz {
    //! **The quadratic about the nearest point over a box is no wider
    //! than the moved offset's own reading, in any regime**: a
    //! counterexample search over boxed starts whose run holds the
    //! approach back over all, part or none of the box.

    test_utils::gated_to![
        "crates/geom-brep/src/curve_face/line_quadric.rs",
        "crates/geom/src/surfaces/cone_slope.rs",
        "crates/geom-core/src/exact.rs",
    ];

    use super::*;

    /// The run `(−span, span)` either side of the start.
    fn run<T: Real>(span: T) -> (T, T) {
        (T::zero() - span, span)
    }
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Real, UnitVec3};
    use test_utils::fuzz;

    /// The moved offset's own reading of the wall's `c`:
    /// `|w₀⊥ + d⊥·shift|² − r²`, with the shift clamped to the run.
    fn moved_c(line: geom::Line<Interval>, radius: f64, span: f64) -> Interval {
        let wall = geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0).map(Interval::from_f64),
            dir: UnitVec3::exact_z(),
        };
        let (q, d) = (line.origin, line.dir.get());
        let w0p = wall.offset(q);
        let dp = d - wall.dir.get() * d.dot(wall.dir.get());
        let span = Interval::from_f64(span);
        let shift = ((Interval::from_f64(0.0) - w0p.dot(dp)) / dp.norm_squared())
            .max(Interval::from_f64(0.0) - span)
            .min(span);
        (w0p + dp * shift).norm_squared() - Interval::from_f64(radius).powi(2)
    }

    /// **`c` over a boxed start is no wider than the moved offset's
    /// reading and holds every member's**, over starts the box moves
    /// across the line or along it, so that the run holds the approach
    /// back over all, part or none of the box.
    /// With the moved offset met first, no wider holds by construction,
    /// so the row guards that the meet stays: it goes red if the meet is
    /// dropped for the clamped form alone, or if the clamped form is
    /// wrong enough to be disjoint from the moved offset's reading.
    #[test]
    fn the_nearest_points_c_is_no_wider_than_the_moved_offsets() {
        let mut rng = fuzz::start("line_quadric::nearest_c_no_wider");
        let wall = geom::Line {
            origin: Point3::new(0.0, 0.0, 0.0).map(Interval::from_f64),
            dir: UnitVec3::exact_z(),
        };
        let mut off = Vec::new();
        let n = fuzz::scaled(400);
        for case in 0..n {
            let r = rng.log_uniform(1e-4, 1e2);
            let tilt = rng.log_uniform(1e-3, 1.5);
            let turn = rng.range(0.0, core::f64::consts::TAU);
            let d = Vec3::new(tilt.sin() * turn.cos(), tilt.sin() * turn.sin(), tilt.cos());
            let across = Vec3::new(-turn.sin(), turn.cos(), 0.0) * (r * rng.log_uniform(1e-3, 3.0));
            let back = r * rng.log_uniform(1e-2, 1e3) / tilt.sin();
            let span = back * rng.range(0.5, 1.5);
            let q0 = Point3::new(across.x, across.y, r * rng.unit()) + d * back;
            let width = r * rng.log_uniform(1e-4, 1.0);
            // Across the line, or along it so the clamp binds over part
            // of the box.
            let v = if rng.below(2) == 0 {
                Vec3::new(
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                    rng.range(-1.0, 1.0),
                ) * width
            } else {
                d * (back * rng.range(0.1, 1.0))
            };
            let u = Interval::from_bounds(-1.0, 1.0);
            let lift = Interval::from_f64;
            let q = Point3::new(
                lift(q0.x) + lift(v.x) * u,
                lift(q0.y) + lift(v.y) * u,
                lift(q0.z) + lift(v.z) * u,
            );
            let line = geom::Line {
                origin: q,
                dir: UnitVec3::along(d.map(lift)),
            };
            let got = wall_quadratic(line, (wall, lift(r)), run(lift(span))).coeffs[2];
            let base = moved_c(line, r, span);
            let (gw, bw) = (got.hi() - got.lo(), base.hi() - base.lo());
            if gw > bw {
                off.push(format!(
                    "case {case}: c [{:e}, {:e}] is wider than the moved offset's [{:e}, {:e}]",
                    got.lo(),
                    got.hi(),
                    base.lo(),
                    base.hi()
                ));
            }
            for k in 0..=4 {
                let um = -1.0 + f64::from(k) / 2.0;
                let member = geom::Line {
                    origin: q0 + v * um,
                    dir: geom::stated_direction(d.normalize()),
                };
                let at = wall_quadratic(
                    member,
                    (
                        geom::Line {
                            origin: Point3::new(0.0, 0.0, 0.0),
                            dir: UnitVec3::exact_z(),
                        },
                        r,
                    ),
                    run(span),
                )
                .coeffs[2];
                let slack = 1e-9 * (at.abs() + r * r);
                if !(got.lo() - slack <= at && at <= got.hi() + slack) {
                    off.push(format!(
                        "case {case}: member {um}'s c {at:e} outside [{:e}, {:e}]",
                        got.lo(),
                        got.hi()
                    ));
                }
            }
            if off.len() > 8 {
                break;
            }
        }
        assert!(off.is_empty(), "{}: {off:#?}", fuzz::replay());
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::panic)]
mod cone_form_fuzz {
    //! **The cone's quadratic at `f64` against its exact values**: a
    //! counterexample search at the point of the line the reading took.

    use super::*;
    use crate::exact_q::Q;
    use geom_core::UnitVec3;
    use test_utils::fuzz;

    /// **The quadratic rounds at the apex's distance, and never at its
    /// square.** `C`, over the factor between it and the residual, is the
    /// point's distance off the cone: within `32u` of the exact one times the
    /// line's reach, the distance of its point of statement and of the apex
    /// together. `B` is within that reach's `32u` too, and `A` within `32u` of
    /// the sines of the line and of the cone, so a narrow cone's keeps its
    /// digits. Cones from 0.02° up, of radius `10⁻⁴` to `10³` m at the run, each
    /// read over a run of lines that cross it, pass it, or lie along a
    /// generator to within `10⁻⁹`, started up to `10³` radii out.
    ///
    /// Mutant, red: `cos²α·|w|² − (w·â)²` from the apex, for `C`.
    #[test]
    fn the_cones_quadratic_rounds_at_the_apexs_distance() {
        let mut rng = fuzz::start("line_quadric::cone_form");
        let mut worst = [0.0f64; 3];
        let mut off = Vec::new();
        for case in 0..fuzz::scaled(10_000) {
            let r = rng.log_uniform(1e-4, 1e3);
            let alpha: f64 = if rng.below(4) == 0 {
                rng.range(0.05, 1.45)
            } else {
                rng.log_uniform(3.5e-4, 0.05)
            };
            let sign = if rng.below(2) == 0 { 1.0 } else { -1.0 };
            let lean = sign * rng.log_uniform(1e-9, 1.5);
            let sideways = rng.range(-1.0, 1.0);
            // About the generator through `(r, 0)`, by `lean` of a direction
            // across it.
            let along = Vec3::new(alpha.sin(), 0.0, alpha.cos());
            let across = Vec3::new(alpha.cos(), sideways, -alpha.sin()).normalize();
            let d = along * lean.cos() + across * lean.sin();
            let apex = Point3::new(rng.unit(), rng.unit(), rng.unit());
            let on = apex + Vec3::new(r * rng.range(0.9, 1.1), 0.0, r / alpha.tan());
            let back = r * rng.log_uniform(1e-3, 1e3);
            let line = geom::Line {
                origin: on - d * back,
                dir: UnitVec3::along(d),
            };
            let cone = geom::Line {
                origin: apex,
                dir: UnitVec3::exact_z(),
            };
            let slope = geom::ConeSlope::fixture_half_angle(alpha);
            let run = (back - r * rng.unit(), back + r * rng.unit());
            let got = line_cone_quadratic(line, cone, slope, run);
            assert!(
                run.0 <= got.shift && got.shift <= run.1,
                "the run holds the point"
            );
            let (q, dir) = (line.origin, line.dir.get());
            let at = |o: f64, a: f64, di: f64| {
                Q::of(o)
                    .sub(&Q::of(a))
                    .add(&Q::of(di).mul(&Q::of(got.shift)))
            };
            let w = [
                at(q.x, apex.x, dir.x),
                at(q.y, apex.y, dir.y),
                at(q.z, apex.z, dir.z),
            ];
            let dq = [Q::of(dir.x), Q::of(dir.y), Q::of(dir.z)];
            let (sin2, cos2) = slope.squares();
            let form = |x: &[Q; 3], y: &[Q; 3]| {
                let flat = x[0].mul(&y[0]).add(&x[1].mul(&y[1]));
                flat.mul(&Q::of(cos2))
                    .sub(&x[2].mul(&y[2]).mul(&Q::of(sin2)))
            };
            let reach = (q - apex).norm() + got.shift.abs();
            let u = 32.0 * geom_core::UNIT_ROUNDOFF;
            let flat = dir.x.hypot(dir.y);
            let held = [
                u * (flat + sin2.sqrt()),
                u * reach,
                u * reach * factor_at(line, (cone, slope), got.shift),
            ];
            let exact = [form(&dq, &dq), form(&w, &dq), form(&w, &w)];
            for (k, (x, held)) in exact.iter().zip(held).enumerate() {
                let (d, held) = (x.sub(&Q::of(got.coeffs[k])).abs(), Q::of(held));
                worst[k] = worst[k].max(d.ratio(&held));
                if !d.le(&held) {
                    off.push(format!(
                        "case {case}: {} off by {:.3} of its bound, half-angle {alpha:e}, \
                         radius {r:e}, lean {lean:e}",
                        ["A", "B", "C"][k],
                        d.ratio(&held)
                    ));
                }
            }
            if off.len() > 8 {
                break;
            }
        }
        println!("A, B and C reach {worst:.3?} of their bounds");
        assert!(off.is_empty(), "{}: {off:#?}", fuzz::replay());
    }
}
