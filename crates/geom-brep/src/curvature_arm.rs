//! **The curvature arms' home**: a lever read off a carrier's own
//! curvature (`crates/geom-core/README.md`, "Levers and extents": a
//! verdict's lever arm is a read of the consumed extent, a curvature arm
//! `1/κ_rel`, or the session box). Each reader here takes the carrier it
//! reads. Two kinds of reader also take a point, which is the caller's to
//! answer for: one reads that point's distance from the carrier's axis
//! ([`curvature_lever_arm`] on a cone, [`parallel_curvature_arm`]), and
//! [`chart_curvature_arm`] reads a spline chart's certified arm at the
//! point, over a reach, through the scalar's lane.
//!
//! The radii those arms are minted from are read here too, as lengths,
//! for a reader that wants the radius itself rather than an arm
//! ([`principal_radius`], [`parallel_radius`]): a radius of curvature
//! charged as a sagitta's (`crate::min_radius_of_curvature_toward`) is
//! geometry, and one table holds it.
//!
//! `geom_core::Lever`'s bare curvature doors are this file's to call.
//! `scripts/gates/lever-doors.sh` pins the references that still stand
//! elsewhere, each a site with a number where a carrier belongs.

use geom::{Circle, Curve3, NurbsSurface, Surface};
use geom_core::spline::SpanLocate;
use geom_core::{Lever, Point3, Real, poison};

/// The local curvature lever arm of `s` at `p` (`implicit`'s module
/// docs): the chart's own length scale, `f64::MAX` for a plane (the practical
/// `min` identity — see those docs for why not `+∞`), poison for
/// [`Surface::Nurbs`].
///
/// Per kind: sphere/cylinder — the radius; elliptic cylinder — the rate
/// of its chart's `u` at `p`, a radius of no curvature (`section_rate`);
/// cone — the radial distance ρ of `p` from the axis; torus — the tube
/// radius `r`; spheroid — the lesser principal radius at `p`
/// ([`spheroid_radius`]). On all but the spheroid it is the scale the
/// implicit forms are normalized by (`|∇F| − 1` is the elevation over it;
/// on a spheroid it is not, and a reader of its elevation reads the
/// residual), which is how its readers use it: to meter a
/// dimensionless residual or a relative curvature as a length at the
/// chart's own scale (`face_normal`'s on-chart certificate, the
/// dihedral fold, the contact and SSI jet checks). Each value but an
/// elliptic cylinder's is a principal radius of curvature at `p` (the
/// torus's along its meridian), so it is minted as a curvature arm
/// ([`Lever::curvature_radius`]).
///
/// **It is NOT a bound on the curvature on a fat torus.** On a ring
/// with `R < 2r` the inner equator bends at `1/(R − r)`, harder than
/// the tube's `1/r`. A reader that charges a SAGITTA against the
/// tightest bend wants [`crate::min_radius_of_curvature`] instead, and the two
/// must not be swapped: a smaller value here LOOSENS the readers above
/// (their margins shrink toward Zero), while a smaller radius of
/// curvature tightens a sagitta charge.
pub fn curvature_lever_arm<T: Real>(s: &Surface<T>, p: Point3<T>) -> Lever<T> {
    Lever::curvature_radius(principal_radius(s, p))
}

/// **The tighter bend of two surfaces at `p`**, as an arm: the lesser of
/// their least radii of curvature ([`crate::min_radius_of_curvature`]).
#[must_use]
pub(crate) fn tighter_bend<T: Real>(a: &Surface<T>, b: &Surface<T>, p: Point3<T>) -> Lever<T> {
    let bend = |s| crate::min_radius_of_curvature(s, p);
    Lever::curvature_radius(bend(a).min(bend(b)))
}

/// **An elliptic section's chart arm where no point of it is at hand**: its
/// lesser semi-axis, which the chart moves no slower than anywhere.
#[must_use]
pub(crate) fn section_arm<T: Real>(section: geom::SectionAxes<T>) -> Lever<T> {
    Lever::curvature_radius(section.least())
}

/// **The lever a turn of a cylinder's rulings is read at**: the least its chart
/// moves, a round one's radius and an elliptic one's [`section_arm`].
#[must_use]
pub(crate) fn cylinder_arm<T: Real>(wall: &Surface<T>) -> Lever<T> {
    match wall {
        Surface::EllipticCylinder { section, .. } => section_arm(*section),
        _ => uniform_curvature_arm(wall),
    }
}

/// **A spline chart's curvature arm at a jet of it**, within `extent`:
/// the radius of its largest principal curvature there
/// ([`crate::shape_operator::max_principal_curvature`]) folded with the
/// extent ([`Lever::within_curvature`]), the pointwise counterpart of
/// [`curvature_lever_arm`]'s per-kind radius, which the two agree with on
/// a sphere or a cylinder. A flat jet reads the extent; a singular chart
/// reads poison. The one spelling of a chart's arm at a jet: the station
/// reader's ([`crate::dihedral`]) at the session box, a placed foot's
/// ([`crate::dihedral_side::chart_normal_at`]) at the faces' reach.
pub(crate) fn chart_jet_arm<T: Real>(jet: &geom::SurfaceJet<T>, extent: Lever<T>) -> Lever<T> {
    extent.within_curvature(crate::shape_operator::max_principal_curvature(jet))
}

/// **The principal radius [`curvature_lever_arm`] levers at, as a
/// length**: a cone's parallel radius at `p` ([`parallel_radius`]), a
/// spheroid's lesser principal radius on the parallel through `p`
/// ([`spheroid_radius`]), any other surface's uniform radius
/// ([`uniform_radius`]).
#[must_use]
pub(crate) fn principal_radius<T: Real>(s: &Surface<T>, p: Point3<T>) -> T {
    match s {
        Surface::Cone(_) => parallel_radius(s, p),
        Surface::Spheroid { radii, .. } => spheroid_radius(*radii, parallel_radius(s, p)),
        Surface::EllipticCylinder { frame, section } => section_rate(frame, *section, p),
        _ => uniform_radius(s),
    }
}

/// **A spheroid's lesser principal radius on its parallel of radius
/// `rho`**: `√q·min(q, a²)/(a·c)` with `q = a² + (c² − a²)·ρ²/a²`, the
/// square of a meridian's rate in the latitude there. Its two principal
/// radii are `q^{3/2}/(a·c)` along the meridian and `a·√q/c` across it.
/// Monotone in `ρ`: from `a²/c` at a pole to `min(a, c²/a)` at the equator.
fn spheroid_radius<T: Real>(radii: geom::SpheroidRadii<T>, rho: T) -> T {
    let (a, c) = (radii.equatorial_radius(), radii.polar_radius());
    let (a2, c2) = (a.powi(2), c.powi(2));
    let q = a2 + (c2 - a2) * (rho / a).powi(2);
    q.sqrt() * q.min(a2) / (a * c)
}

/// **A spheroid's curvature arm that no point of it is under**: its
/// lesser principal radius where that is least, at a pole of a long one
/// and at the equator of a flat one.
#[must_use]
pub(crate) fn least_spheroid_arm<T: Real>(radii: geom::SpheroidRadii<T>) -> Lever<T> {
    Lever::curvature_radius(radii.least_curvature_radius())
}

/// **The arm of a turn about the axis at a sphere's or a spheroid's
/// equator**, its parallel of greatest radius.
///
/// # Panics
///
/// On any other kind.
#[must_use]
pub(crate) fn equatorial_arm<T: Real>(s: &Surface<T>) -> Lever<T> {
    match s {
        Surface::Spheroid { radii, .. } => Lever::curvature_radius(radii.equatorial_radius()),
        Surface::Sphere { .. } => uniform_curvature_arm(s),
        _ => unreachable!("equatorial_arm: only a sphere and a spheroid close over their poles"),
    }
}

/// **An elliptic cylinder's length scale at `p`**: the length of the
/// section's semi-diameter conjugate to the one through `p`,
/// `√(a²·sin² u + b²·cos² u)` at `p`'s chart `u`, which is the rate of
/// the chart's `u` there. It lies between the two semi-axes.
///
/// A turn is metered at how far the wall reaches while it lasts. The
/// section's radius of curvature is a circle's radius too, and it is
/// neither: at the sharp end of a `1 : b` section it is `b²`, far shorter
/// than the wall, so a turn that swings the whole wall clear would read as
/// none, and at the flat side `1/b`, longer than the wall is wide.
fn section_rate<T: Real>(frame: &geom::Frame<T>, section: geom::SectionAxes<T>, p: Point3<T>) -> T {
    let (a, b) = (section.semi_u(), section.semi_v());
    let (x, y) = section.unit_of(frame, p - frame.origin());
    ((a * y).powi(2) + (b * x).powi(2)).sqrt() / (x.powi(2) + y.powi(2)).sqrt()
}

/// **A cone's curvature arm along a ruling between two of its points**:
/// the greater of its parallel radii there, as the arm, and each radius
/// over it. The greater is taken by value, so a dual reads the end its
/// value does.
#[must_use]
pub(crate) fn ruling_arm<T: Real>(cone: &Surface<T>, ends: [Point3<T>; 2]) -> (Lever<T>, [T; 2]) {
    let [a, b] = ends.map(|p| principal_radius(cone, p));
    let far = a.max(b);
    (Lever::curvature_radius(far), [a / far, b / far])
}

/// **A cone's curvature arm over a piece of a spline carrier**, from
/// below and from above, off the squared parallel radius the piece holds
/// ([`crate::contact::Parallel`]).
#[must_use]
pub(crate) fn parallel_arms<T: geom_core::Decide>(
    radius: &crate::contact::Parallel<T>,
) -> (Lever<T>, Lever<T>) {
    let (lo, hi) = radius.bounds();
    (Lever::curvature_radius(lo), Lever::curvature_radius(hi))
}

/// **An analytic face's curvature arm bounded over a stretch**, from
/// below and from above: [`curvature_lever_arm`] at every point of
/// `carrier` over `span`. A uniform arm where the face's is the same at
/// every point ([`uniform_curvature_arm`]); a cone's parallel radius, the
/// carrier's distance from its axis
/// ([`crate::contact::parallel_radii_along`]), on any carrier; a
/// spheroid's radius ([`spheroid_radius`]) at the two ends of that
/// distance, in which it is monotone; an elliptic cylinder's two
/// semi-axes, which its arm lies between everywhere.
/// `None` for a spline face, whose arm is [`chart_arm_over`]'s, or for a
/// cone or a spheroid along a carrier that is none of a line, a conic or a
/// spline.
#[must_use]
pub(crate) fn arms_along<T: geom_core::Decide>(
    s: &Surface<T>,
    carrier: &Curve3<T>,
    span: (T, T),
) -> Option<(Lever<T>, Lever<T>)> {
    match *s {
        Surface::Nurbs(_) | Surface::Approx(_) => None,
        Surface::Spheroid { frame, radii } => {
            let (lo, hi) = crate::contact::parallel_radii_along(
                (frame.origin(), frame.axis()),
                carrier,
                span,
            )?;
            let (a, b) = (spheroid_radius(radii, lo), spheroid_radius(radii, hi));
            Some((
                Lever::curvature_radius(a.min(b)),
                Lever::curvature_radius(a.max(b)),
            ))
        }
        Surface::EllipticCylinder { section, .. } => Some((
            Lever::curvature_radius(section.least()),
            Lever::curvature_radius(section.greatest()),
        )),
        Surface::Cone(cone) => {
            let (lo, hi) = crate::contact::parallel_radii_along(
                (cone.held_point(), cone.axis()),
                carrier,
                span,
            )?;
            Some((Lever::curvature_radius(lo), Lever::curvature_radius(hi)))
        }
        _ => {
            let arm = uniform_curvature_arm(s);
            Some((arm, arm))
        }
    }
}

/// **The most that an analytic face bends across an edge on `carrier` over
/// `span`**, unsigned and from above: a cylinder's bend there ([`across_a_cylinder`]),
/// an elliptic one's with its section's own over the span
/// ([`section_radius_along`]), a cone's beside a circle
/// ([`across_a_cones_rim`]), a torus's beside a conic
/// ([`across_a_tubes_rim`]), and any other face's any way: [`arms_along`]'s arm is the face's
/// own length scale, which a torus bends more sharply than beside its hole.
/// `None` for a plane, and for a face that no reading here bounds, whose arm
/// is not read either.
///
/// A spindle's parallel closes at its apexes and bends without bound there.
/// Over a stretch that reaches one its tube's bend alone is said: the edge's
/// stations read how it bends across the edge.
#[must_use]
pub(crate) fn sharpest_bend_along<T: geom_core::Decide>(
    s: &Surface<T>,
    carrier: &Curve3<T>,
    span: (T, T),
) -> Option<T> {
    let radius = match s {
        Surface::Plane { .. } => return None,
        Surface::EllipticCylinder { frame, section } => {
            section_radius_along((frame, *section), carrier, span)
        }
        Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
            let (major, minor) = s.revolved_radii();
            let (lo, hi) = crate::contact::parallel_radii_along(
                (frame.origin(), frame.axis()),
                carrier,
                span,
            )?;
            // The least is the root of a square's lower bound, so a rounding of
            // the greatest's square is a half of its digits here.
            if !(lo - hi / T::integer(1_u32 << 24)).structure_positive() {
                return Some(T::one() / minor);
            }
            let about = |rho: T| (rho - major).abs() / rho;
            let sharpest = T::one().max(about(lo)).max(about(hi)) / minor;
            return Some(match carrier.conic() {
                Some(conic) => sharpest.min(across_a_tubes_rim(conic, frame, minor, lo)),
                None => sharpest,
            });
        }
        _ => arms_along(s, carrier, span)?.0.length(),
    };
    let across = match s {
        Surface::Cylinder { frame, .. } | Surface::EllipticCylinder { frame, .. } => {
            across_a_cylinder(frame.axis(), carrier)
        }
        Surface::Cone(cone) => across_a_cones_rim(cone, carrier),
        _ => T::one(),
    };
    Some(across / radius)
}

/// **The least radius of curvature of an elliptic cylinder's section along
/// `carrier` over `span`**, from below: `a²b²·(x²/a⁴ + y²/b⁴)^{3/2}` at the
/// section's `(x, y)`, each read no farther from its axis than the carrier's
/// cover comes, and no less than the section's sharpest.
fn section_radius_along<T: geom_core::Decide>(
    (frame, section): (&geom::Frame<T>, geom::SectionAxes<T>),
    carrier: &Curve3<T>,
    (t0, t1): (T, T),
) -> T {
    let sharpest = section.sharpest();
    let Ok(cover) = carrier.cover_over(geom::cover::ParamWindow::new(t0, t1)) else {
        return sharpest;
    };
    let (a, b) = (section.semi_u(), section.semi_v());
    let off = |dir: geom_core::Vec3<T>| {
        let (lo, hi) = cover.range_along(frame.origin(), dir);
        lo.max(-hi).max(T::zero())
    };
    let (x, y) = (off(frame.u_ref()), off(frame.v_ref()));
    let slope2 = (x / a.powi(2)).powi(2) + (y / b.powi(2)).powi(2);
    let here = (a * b).powi(2) * slope2 * slope2.sqrt();
    sharpest.max(here)
}

/// **The most of a cone's bend that falls across a carrier on it**: its rulings
/// do not bend, so where the edge leans `c` off the parallel through its point
/// ([`lean_off_parallels`]) the direction square to it bends by `c²` of the
/// parallel's.
fn across_a_cones_rim<T: Real>(cone: &geom::Cone<T>, carrier: &Curve3<T>) -> T {
    lean_off_parallels((cone.held_point(), cone.axis()), carrier).powi(2)
}

/// **The sine that `carrier` leans by off the parallels about an axis**, from
/// above, at its every point; `1` for any carrier but a circle.
///
/// The edge and the parallel are square to the ways out from the circle's
/// centre and from the axis, in planes whose normals stand `|n ∓ a|` apart. The
/// ways out are the radius and it less the step from the centre to the point's
/// foot on the axis, which is no more than the centre's distance `d` from the
/// axis and `r·|n ∓ a|` along it. So `c ≤ 3|n ∓ a| + 2d/r`, and a parallel is
/// charged none.
#[expect(
    clippy::disallowed_methods,
    reason = "a decision on the circle's stored centre, owed a reading through the position (work/curve/a-circles-centre-is-read-as-a-datum-under-the-conic-gate.md)"
)]
fn lean_off_parallels<T: Real>(
    (on, a): (geom_core::Point3<T>, geom_core::Vec3<T>),
    carrier: &Curve3<T>,
) -> T {
    let Curve3::Circle(circle) = carrier else {
        return T::one();
    };
    let n = circle.axis();
    let apart = (n - a).norm().min((n + a).norm());
    let off = (geom::Conic::center(circle) - on).cross(a).norm();
    let lean = T::integer(3) * apart + T::integer(2) * off / circle.radius();
    lean.min(T::one())
}

/// **How fast an analytic face's bend across an edge on `carrier` over `span`
/// changes along it**, per length, from above; `None` where no reading here
/// bounds it.
///
/// Across the edge is `d = n̂ × τ̂`, so along it `k = II(d, d)` changes by
/// `∇II(τ, d, d)`, and by `2κ_g·II(d, τ)` as `d` turns in the face with the
/// carrier, `κ_g` no more than the carrier's own curvature `κ_c`.
///
/// - A sphere's `II` is `1/r` of its metric, and a plane's is zero: none.
/// - A cylinder of either kind bends along its section's direction `e` alone:
///   `II(d, τ)` is `1/ρ` of `(d·e)(τ·e)`, and `∇II` the section's own change of
///   bend, `(3/ρ²)·w/(1 + w²)³ ≤ 0.78/ρ²` at its sharpest radius `ρ`
///   ([`crate::tangent`] derives it), none for a round one, times `τ·e`. A
///   ruling has no `τ·e`, and a rim square to the axis no `d·e`.
/// - A surface of revolution bends along its meridian and its parallel by `κ_m`
///   and `κ_p`, a `D` apart, and by Codazzi `κ_p` changes along the meridian by
///   no more than `D/ρ`, `ρ` the distance from the axis. An edge that leans off
///   the parallels by the sine `c` so changes by `c·(2κ_c·D + κ_m′ + 2D/ρ)` at
///   most, and one along a parallel by none. A cone's `D` is under `1/ρ`; a
///   torus's and a spindle's is `R/(rρ)`; a spheroid's is under one over its
///   least radius of curvature `s`, its meridian an ellipse whose bend changes
///   by the section's bound above.
#[must_use]
pub(crate) fn bend_rate_along<T: geom_core::Decide>(
    s: &Surface<T>,
    carrier: &Curve3<T>,
    span: (T, T),
) -> Option<T> {
    let (one, two) = (T::one(), T::integer(2));
    let turn = || geom::carrier_speed::curvature_hi_over(carrier, span);
    let oval = T::from_f64(0.78);
    let on_a_cylinder = |axis: geom_core::Vec3<T>, radius: T, bending: T| {
        let off = match carrier {
            Curve3::Line(line) => line.dir.get().cross(axis).norm(),
            _ => one,
        };
        off * (two * turn() * lean_to_an_axis(axis, carrier) / radius + bending)
    };
    let (frame, differ, changing): (_, T, T) = match s {
        Surface::Plane { .. } | Surface::Sphere { .. } => return Some(T::zero()),
        Surface::Nurbs(_) | Surface::Approx(_) => return None,
        Surface::Cylinder { frame, radius } => {
            return Some(on_a_cylinder(frame.axis(), radius.get(), T::zero()));
        }
        Surface::EllipticCylinder { frame, section } => {
            let sharpest = section.sharpest();
            let bending = oval / sharpest.powi(2);
            return Some(on_a_cylinder(frame.axis(), sharpest, bending));
        }
        // `D·ρ`, which the distance from the axis divides below.
        Surface::Cone(cone) => ((cone.held_point(), cone.axis()), one, T::zero()),
        Surface::Torus { frame, .. } | Surface::Spindle { frame, .. } => {
            let (major, minor) = s.revolved_radii();
            (
                (frame.origin(), frame.axis()),
                major.abs() / minor,
                T::zero(),
            )
        }
        Surface::Spheroid { frame, radii } => {
            let sharpest = least_spheroid_arm(*radii).length();
            let changing = oval / sharpest.powi(2);
            ((frame.origin(), frame.axis()), one, changing)
        }
    };
    let (lo, _) = crate::contact::parallel_radii_along(frame, carrier, span)?;
    if !lo.structure_positive() {
        return None;
    }
    let differ = match s {
        Surface::Spheroid { radii, .. } => one / least_spheroid_arm(*radii).length(),
        _ => differ / lo,
    };
    let lean = lean_off_parallels(frame, carrier);
    Some(lean * (two * turn() * differ + changing + two * differ / lo))
}

/// **How a torus or a spindle bends across a conic on it, no more**: `κ_par +
/// c²/r`, with `c` how far the edge leans to the parallel through its point.
/// The parallel's own bend is at most `1/ρ`, `ρ` the least the edge stands
/// from the axis, and the tube's falls across the edge as it leans.
///
/// The edge's tangent is square to its plane's normal `n`, so `c² ≤ 1 −
/// (n·e)²` for the parallel's direction `e`, which is `a` crossed with the way
/// `w` out from the axis. That is `(n·a)² + (n·w)²/ρ²`, where `|n·w|` is no
/// more than the plane's offset from the centre and `|n·a|` of the tube's
/// height. A section of the tube through the axis has neither.
fn across_a_tubes_rim<T: Real>(
    conic: &dyn geom::Conic<T>,
    frame: &geom::Frame<T>,
    minor: T,
    rho: T,
) -> T {
    let (on, n) = (conic.point_at(T::zero()), conic.axis());
    let lean = n.dot(frame.axis()).abs();
    let out = (on - frame.origin()).dot(n).abs() + lean * minor;
    (T::one() / rho) + (lean.powi(2) + (out / rho).powi(2)) / minor
}

/// **The most of a cylinder's bend that falls across an edge on it**: its
/// rulings do not bend, so where the edge leans `d·a` to the axis `a` the
/// direction square to it bends by `(d·a)²` of the circle's. A line's lean is
/// its direction's; that of a curve in a plane is no more than the plane's
/// normal stands off the axis, so a rim square to the axis is charged none.
fn across_a_cylinder<T: Real>(axis: geom_core::Vec3<T>, carrier: &Curve3<T>) -> T {
    lean_to_an_axis(axis, carrier).powi(2)
}

/// `|τ̂·a|` along `carrier`, from above ([`across_a_cylinder`]).
fn lean_to_an_axis<T: Real>(axis: geom_core::Vec3<T>, carrier: &Curve3<T>) -> T {
    let lean = match (carrier, carrier.conic()) {
        (Curve3::Line(line), _) => line.dir.get().dot(axis).abs(),
        (_, Some(conic)) => conic.axis().cross(axis).norm(),
        _ => T::one(),
    };
    lean.min(T::one())
}

/// **The arm of a ring's bend round its axis** at the distance `off` from
/// it: `off·√(r/R)`, whose square is one over how fast that bend,
/// `(R − off)/(off·r)`, changes with `off`.
#[must_use]
pub(crate) fn round_a_ring<T: Real>(ring: &geom::RingTorus<T>, off: T) -> Lever<T> {
    Lever::curvature_radius(off * (ring.minor_radius() / ring.major_radius()).sqrt())
}

/// An arm over an edge, as one cut of a spline chart's cells bounds it
/// ([`chart_arm_over`]).
#[derive(Clone, Copy, Debug)]
pub(crate) struct EdgeArm {
    /// The bound from below, `None` where the read refuses.
    pub(crate) arm: Option<Lever<f64>>,
    /// The cut that bounds the chart more tightly, where there is one
    /// ([`crate::ChartArmCells::beside_edge`]).
    pub(crate) finer: Option<crate::CellResolution>,
}

/// **A spline chart's curvature arm bounded from below over an edge**:
/// `read` (the lane's [`crate::NurbsLane::chart_arm`]) once, off the
/// chart's cells at `cut`, at the middle of `carrier` over `span`, every
/// cell counted at its distance from there less the carrier's length from
/// the middle to its farther end ([`crate::ChartArmCells::arm_within`]): no
/// cell is nearer any point of the edge than that, so the arm bounds the
/// chart's at every point of the edge from below. A middle or a reach known
/// to a bracket is read outward ([`crate::ChartArmCells::arm_outward`]).
/// The arm is an `f64` bound, and enters no `T`.
#[must_use]
pub(crate) fn chart_arm_over<T: geom_core::Decide>(
    (read, cut): (crate::ArmReader<T>, crate::CellResolution),
    chart: &NurbsSurface<T>,
    carrier: &Curve3<T>,
    (a, b): (T, T),
    reach: Lever<T>,
) -> EdgeArm {
    let Ok((cells, ends)) = read(chart, cut) else {
        return EdgeArm {
            arm: None,
            finer: None,
        };
    };
    let within = || {
        let m = geom::mid_param(a, b);
        let far = geom::carrier_speed::length_hi(carrier, a, m)
            .max(geom::carrier_speed::length_hi(carrier, m, b));
        let middle = crate::certify::point_ends(carrier.eval(m), ends)?;
        cells
            .arm_outward(middle, ends(far)?.hi(), ends(reach.length())?)
            .ok()
    };
    EdgeArm {
        arm: within().map(Lever::curvature_radius),
        finer: cells.finer(),
    }
}

/// **A circle's curvature arm**: its radius, the arm of a turn of its
/// plane or along it.
#[must_use]
pub fn circle_curvature_arm<T: Real>(circle: &Circle<T>) -> Lever<T> {
    Lever::curvature_radius(circle.radius())
}

/// **`arm`, no longer than `carrier`'s radius of curvature at `t`**:
/// the lesser of the two, `κ = |C′ × C″| / |C′|³` read off the carrier's
/// own derivatives there. A straight carrier (`κ = 0`) reads `arm`.
#[must_use]
pub fn within_carrier_bend<T: SpanLocate>(arm: Lever<T>, carrier: &Curve3<T>, t: T) -> Lever<T> {
    let (d1, d2) = (carrier.deriv(t), carrier.deriv2(t));
    arm.within_curvature(d1.cross(d2).norm() / d1.norm().powi(3))
}

/// **A surface's curvature arm where it is the same at every point**
/// ([`curvature_lever_arm`] with no point to read at): a sphere's or a
/// cylinder's radius, a torus's or a spindle's tube radius, `f64::MAX`
/// for a plane. Poison for a cone, whose arm is its parallel's radius
/// through the point read, for an elliptic cylinder, whose arm varies
/// round its section, for a spheroid, whose curvature varies along
/// its meridian, and for a spline.
#[must_use]
pub fn uniform_curvature_arm<T: Real>(s: &Surface<T>) -> Lever<T> {
    Lever::curvature_radius(uniform_radius(s))
}

/// **The arm of the sphere that a spheroid is a stretch of**, of its
/// equatorial radius: what a reading taken on that sphere levers at. It is
/// no arm of the spheroid, whose curvature is not uniform
/// ([`uniform_curvature_arm`] has none for it).
pub(crate) fn stretched_sphere_arm<T: Real>(radii: geom::SpheroidRadii<T>) -> Lever<T> {
    Lever::curvature_radius(radii.equatorial_radius())
}

/// **The radius [`uniform_curvature_arm`] levers at, as a length.**
#[must_use]
fn uniform_radius<T: Real>(s: &Surface<T>) -> T {
    match *s {
        Surface::Plane { .. } => T::from_f64(f64::MAX),
        Surface::Sphere { radius, .. } | Surface::Cylinder { radius, .. } => radius.get(),
        Surface::Torus { .. } | Surface::Spindle { .. } => {
            let (_, minor_radius) = s.revolved_radii();
            minor_radius
        }
        // A spline has no implicit form, and its stand-in no closed arm
        // to lend.
        Surface::Cone(_)
        | Surface::EllipticCylinder { .. }
        | Surface::Spheroid { .. }
        | Surface::Nurbs(_)
        | Surface::Approx(_) => poison(),
    }
}

/// **The radius of `s`'s parallel through `p`**: `p`'s distance from the
/// surface's own axis ([`Surface::axis_line`]), the arm of a turn about
/// that axis at `p`, and a cone's whole arm ([`curvature_lever_arm`]).
/// On a torus it is the scale its azimuthal sections bend at, which the
/// tube radius does not bound. Poison for a surface with no axis.
#[must_use]
pub fn parallel_curvature_arm<T: Real>(s: &Surface<T>, p: Point3<T>) -> Lever<T> {
    Lever::curvature_radius(parallel_radius(s, p))
}

/// **The radius of `s`'s parallel through `p`, as a length**: the size
/// [`parallel_curvature_arm`] levers at, for a reader that wants the
/// radius itself (a cone's radius of curvature toward its inside,
/// [`principal_radius`]).
#[must_use]
pub(crate) fn parallel_radius<T: Real>(s: &Surface<T>, p: Point3<T>) -> T {
    s.axis_line().map_or_else(poison, |axis| axis.distance(p))
}

/// **A spline chart's curvature arm at `p` over `reach`, from below**:
/// the certified lower bound `lane` reads on the chart's length scale
/// there ([`crate::NurbsLaneOf::chart_arm`]), an `f64` that enters no `T`.
/// `None` where the scalar has no lane (`None`) or the lane reads no bound.
#[must_use]
pub fn chart_curvature_arm<T: Real>(
    lane: Option<impl crate::NurbsLaneOf<T>>,
    chart: &NurbsSurface<T>,
    p: Point3<T>,
    reach: Lever<T>,
) -> Option<Lever<f64>> {
    let arm = lane?.chart_arm(chart, p, reach.length()).ok()?;
    Some(Lever::curvature_radius(arm))
}

/// [`chart_curvature_arm`] to fold with arms that are read: poison where
/// no bound is, so a decision levered at the fold escalates.
pub(crate) fn chart_arm_or_poison<T: Real>(
    lane: Option<impl crate::NurbsLaneOf<T>>,
    chart: &NurbsSurface<T>,
    p: Point3<T>,
    reach: Lever<T>,
) -> Lever<geom_core::Held<T>> {
    chart_curvature_arm(lane, chart, p, reach).map_or_else(
        || Lever::curvature_radius(poison()).held_read(),
        Lever::held_bound,
    )
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

    use geom::Curve3;
    use geom_core::scalar_map::Included as _;
    use geom_core::test_support::RawEnds as _;
    use geom_core::{Interval, Lever, Point3, Real, Vec3};

    /// **A wall's bend across its rim is read where the rim is**: an elliptic
    /// cylinder flat as `0.5` by `0.025` cut across its axis at a slant bends
    /// by its sharpest at the end of the long axis and by a hundredth of it a
    /// radian on, and a cone does not bend across its parallel, nor
    /// by more than the whole across a circle that is none.
    ///
    /// Red if either is read at the face's own length scale.
    #[test]
    fn a_wall_bends_across_its_rim_by_what_it_does_there() {
        use geom_core::Size;
        let size = Size::fixture;
        let tol = geom_core::Tol::witness();
        let (lean, up): (f64, _) = (0.05, Vec3::unit_z());
        let axis = Vec3::new(1.0, 0.0, lean).normalize();
        let wall = geom::Surface::EllipticCylinder {
            frame: geom::Frame::new(Point3::origin(), axis, Vec3::new(0.0, 1.0, 0.0)),
            section: geom::SectionAxes::fixture(0.5, 0.5 * lean / lean.hypot(1.0), tol),
        };
        let rim = Curve3::circle(Point3::origin(), up, size(0.5), Vec3::new(0.0, 1.0, 0.0));
        let bend = |t: f64| super::sharpest_bend_along(&wall, &rim, (t, t + 0.01)).unwrap();
        let sharpest = 0.5 / (0.5 * lean / lean.hypot(1.0)).powi(2);
        assert!(bend(0.0) <= sharpest * 1.001, "{} {sharpest}", bend(0.0));
        assert!(bend(0.0) > 0.9 * sharpest, "{} {sharpest}", bend(0.0));
        assert!(bend(1.0) < sharpest / 100.0, "{}", bend(1.0));

        let cone = geom::Surface::Cone(geom::Cone::at_apex(
            geom::Frame::new(Point3::origin(), up, Vec3::unit_x()),
            geom::ConeSlope::fixture(1.0),
        ));
        let on = |x: f64| {
            let circle = Curve3::circle(Point3::new(x, 0.0, 1.0), up, size(1.0), Vec3::unit_x());
            super::sharpest_bend_along(&cone, &circle, (0.0, 0.1)).unwrap()
        };
        assert!(on(0.0) < 1e-20, "{}", on(0.0));
        assert!(on(0.9) > 0.5, "{}", on(0.9));
    }

    /// **A face's bend across an edge moves along it by no more than its rate
    /// says**: every kind of analytic face along curves on it that lean, or
    /// that lie along a symmetry of it and move the bend by none.
    ///
    /// Mutants: a rate halved; the parallels' own change left out, red on the
    /// ring's meridian and the cone's ruling.
    #[test]
    fn a_bend_moves_along_its_edge_by_no_more_than_its_rate() {
        use geom::Surface;
        use geom::{Cone, ConeSlope, Frame, Radius, RingTorus, SectionAxes, SpheroidRadii};
        let tol = geom_core::Tol::witness();
        let size = geom_core::Size::fixture;
        let (x, y, z) = (Vec3::unit_x(), Vec3::unit_y(), Vec3::unit_z());
        let frame = Frame::new(Point3::origin(), z, x);
        let round = Surface::Cylinder {
            frame,
            radius: Radius::fixture(1.0, tol),
        };
        let flat = Surface::EllipticCylinder {
            frame,
            section: SectionAxes::fixture(1.0, 0.4, tol),
        };
        let ring = Surface::Torus {
            frame,
            ring: RingTorus::fixture(1.0, 0.4, tol),
        };
        let egg = Surface::Spheroid {
            frame,
            radii: SpheroidRadii::fixture(1.0, 0.4, tol),
        };
        let cone = Surface::Cone(Cone::at_apex(frame, ConeSlope::fixture(1.0)));
        let ball = Surface::Sphere {
            frame,
            radius: Radius::fixture(1.0, tol),
        };
        let o = Point3::origin();
        let slant = |b: f64| Curve3::ellipse(o, y - z, size(1.0), size(b * 2.0_f64.sqrt()), x);
        let parallel = |r: f64, up: f64| Curve3::circle(Point3::new(0.0, 0.0, up), z, size(r), x);
        let edges = [
            ("a slant cut", &round, slant(1.0).unwrap(), false),
            (
                "a slant cut of an oval",
                &flat,
                slant(0.4).unwrap_or_else(|_| unreachable!()),
                false,
            ),
            ("a square cut", &round, parallel(1.0, 0.0), true),
            (
                "a ring's meridian",
                &ring,
                Curve3::circle(Point3::new(1.0, 0.0, 0.0), y, size(0.4), x),
                false,
            ),
            ("a ring's top", &ring, parallel(1.0, 0.4), true),
            (
                "an egg's meridian",
                &egg,
                Curve3::ellipse(o, y, size(1.0), size(0.4), x).unwrap(),
                false,
            ),
            ("an egg's parallel", &egg, parallel(1.0, 0.0), true),
            (
                "a cone's ruling",
                &cone,
                Curve3::line(
                    Point3::new(0.3, 0.0, 0.3),
                    geom_core::UnitVec3::chord(x + z).0,
                ),
                false,
            ),
            ("a cone's parallel", &cone, parallel(1.0, 1.0), true),
            ("a ball's great circle", &ball, parallel(1.0, 0.0), true),
        ];
        for (what, face, edge, still) in &edges {
            let across = |t: f64| {
                let jet = crate::dihedral::FaceJet::Implicit(face);
                crate::parting::across(&jet, edge.eval(t), edge.deriv(t).normalize()).0
            };
            let mut nearest = f64::INFINITY;
            for i in 0..64 {
                let (a, b) = (f64::from(i) * 0.02, f64::from(i + 1) * 0.02);
                let Some(rate) = super::bend_rate_along(face, edge, (a, b)) else {
                    // The egg's axis alone is left unread.
                    assert_eq!(*what, "an egg's meridian");
                    continue;
                };
                if *still {
                    assert!(rate < 1e-12, "{what}: {rate}");
                }
                let run = geom::carrier_speed::length_hi(edge, a, b);
                let moved = (across(b) - across(a)).abs();
                assert!(
                    moved <= rate * run + 1e-12,
                    "{what} at {a}: {moved} {rate} {run}"
                );
                nearest = nearest.min(rate * run / moved.max(1e-9));
            }
            assert!(
                *still || nearest < 100.0,
                "{what} is read loosely: {nearest}"
            );
        }
    }

    /// **A spheroid's arms over a run hold its arm at every point of it**:
    /// along the chords of a flat and of a long one, which its arm rises
    /// along on one and falls on the other.
    ///
    /// Mutants: both arms the greater end's, or both the lesser's.
    #[test]
    fn a_spheroids_arms_over_a_run_hold_each_of_its_points() {
        let tol = geom_core::Tol::witness();
        for (a, c) in [(1.0, 1.5), (1.5, 1.0), (1.0, 10.0), (10.0, 1.0)] {
            let surface = geom::Surface::Spheroid {
                frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
                radii: geom::SpheroidRadii::fixture(a, c, tol),
            };
            let edge = Curve3::line(
                Point3::new(0.2 * a, 0.0, 0.0),
                geom::stated_direction(Vec3::unit_x()),
            );
            let span = (0.0, 0.7 * a);
            let (lo, hi) = super::arms_along(&surface, &edge, span).unwrap();
            for i in 0..=20 {
                let at = edge.eval(span.1 * f64::from(i) / 20.0);
                let arm = super::curvature_lever_arm(&surface, at).length();
                assert!(
                    lo.length() <= arm * (1.0 + 1e-12) && arm <= hi.length() * (1.0 + 1e-12),
                    "({a}, {c}) at {i}: {arm} out of {}..{}",
                    lo.length(),
                    hi.length()
                );
            }
        }
    }

    /// **A spheroid's least arm is its arm where that is least**: no point's
    /// is under it, and some point's is it.
    ///
    /// Mutant: the arm at the other of the pole and the equator.
    #[test]
    fn a_spheroids_least_arm_is_the_least_of_its_points() {
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        for (a, c) in [(1.0, 1.5), (1.5, 1.0), (0.01, 1.0), (1.0, 0.01)] {
            let radii = geom::SpheroidRadii::fixture(a, c, geom_core::Tol::witness());
            let surface = geom::Surface::Spheroid { frame, radii };
            let least = (0..=20)
                .map(|i| surface.eval(0.3, core::f64::consts::FRAC_PI_2 * f64::from(i) / 20.0))
                .map(|p| super::curvature_lever_arm(&surface, p).length())
                .fold(f64::INFINITY, f64::min);
            let arm = super::least_spheroid_arm(radii).length();
            assert!(
                (arm / least - 1.0).abs() < 1e-12,
                "({a}, {c}): {arm}, {least}"
            );
        }
    }

    const FINEST: crate::CellResolution = crate::CellResolution::Sixteenths;

    fn read(
        chart: &geom::NurbsSurface<f64>,
        cut: crate::CellResolution,
    ) -> Result<crate::ArmCells<f64>, crate::ChartArmRefusal> {
        Ok((
            crate::ChartArmCells::beside_edge(&chart.included(), cut)?,
            geom_core::Bounds::ends,
        ))
    }

    /// The ends of the numbers from `lo` to `hi`.
    fn hull((lo, hi): (f64, f64)) -> geom_core::Ends {
        geom_core::Bounds::ends(Interval::from_bounds(lo, hi)).unwrap()
    }

    /// **An edge's arm bounds the chart's arm at every point of the edge
    /// from below.** A tight bump of a chart sits half
    /// a meter off one end of a ten-meter edge: at that end the arm is
    /// read at the bump, while the edge's middle is five meters from it.
    /// The arm over the edge is no longer than the pointwise arm at each
    /// of eleven points along it. Red where the cells are counted at
    /// their distance from the middle alone, with no slack for the
    /// carrier's length to its ends.
    #[test]
    fn an_edges_arm_is_no_longer_than_the_charts_arm_at_its_end() {
        let kv = || {
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap()
        };
        let control = (0..3)
            .flat_map(|i| {
                (0..3).map(move |j| {
                    let (u, v) = (f64::from(i) - 1.0, f64::from(j) - 1.0);
                    let z = if i == 1 && j == 1 { -0.2 } else { 0.0 };
                    Point3::new(10.0 + 0.1 * u, 0.1 * v, z)
                })
            })
            .collect();
        let chart = geom::NurbsSurface::new(kv(), kv(), control, vec![1.0; 9]).unwrap();
        let edge = Curve3::line(
            Point3::new(0.0, 0.0, 0.5),
            geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        );
        let reach = Lever::curvature_radius(100.0);
        let over = super::chart_arm_over((read, FINEST), &chart, &edge, (0.0, 10.0), reach)
            .arm
            .expect("the bump's cells bound an arm")
            .length();
        let cells = crate::ChartArmCells::at_own_count(&chart.included()).unwrap();
        for k in 0..=10 {
            let t = f64::from(k);
            let at = cells.arm(edge.eval(t), reach.length()).unwrap();
            assert!(
                over <= at,
                "at t = {t}: the edge's arm {over} is longer than the chart's {at}"
            );
        }
    }

    /// A wall over `[0, 1]²`, one Bézier span each way, `control` its net
    /// by `u` then `v`, `nv` rows of it, each coordinate `at` it.
    fn wall<T: geom_core::Decide>(
        nv: usize,
        control: &[[f64; 3]],
        at: impl Fn(f64) -> T,
    ) -> geom::NurbsSurface<T> {
        let bezier = |n: usize| {
            let ends = |x: f64| core::iter::repeat_n(x, n);
            let kv =
                geom_core::spline::KnotVector::clamped(ends(0.0).chain(ends(1.0)).collect(), n - 1)
                    .unwrap();
            geom_core::spline::Knots::from(kv).fixture_at(T::from_f64)
        };
        let points: Vec<_> = control
            .iter()
            .map(|q| Point3::new(at(q[0]), at(q[1]), at(q[2])))
            .collect();
        let weights = vec![T::one(); points.len()];
        geom::NurbsSurface::new(bezier(control.len() / nv), bezier(nv), points, weights).unwrap()
    }

    /// The arm over the segment from `a` to `b` within a metre's reach,
    /// as `lane` reads it at `T`.
    fn over<T: geom_core::Decide>(
        lane: impl crate::NurbsLaneOf<T>,
        chart: &geom::NurbsSurface<T>,
        a: [f64; 3],
        b: [f64; 3],
    ) -> Option<Lever<f64>> {
        let whole = Vec3::new(b[0] - a[0], b[1] - a[1], b[2] - a[2]);
        let along = whole.normalize();
        let edge = Curve3::line(
            Point3::new(T::from_f64(a[0]), T::from_f64(a[1]), T::from_f64(a[2])),
            geom::stated_direction(along).fixture_at(T::from_f64),
        );
        super::chart_arm_over(
            (lane.arm_reader(), FINEST),
            chart,
            &edge,
            (T::zero(), T::from_f64(whole.norm())),
            Lever::curvature_radius(T::one()),
        )
        .arm
    }

    /// **A flat wall collapsed to a point bends nowhere, that point
    /// included**: the triangle from the origin, along its side through the
    /// collapsed corner, reads the whole reach, where its cell bounds no
    /// curvature (the normal vanishes there). The same net bowed off its
    /// plane reads no arm. Red where a cell is not asked whether its net
    /// lies flat.
    #[test]
    fn a_flat_wall_collapsed_at_the_edge_reads_the_whole_reach() {
        let o = [0.0; 3];
        let flat = wall::<f64>(2, &[o, o, [1.0, 0.0, 0.0], [0.7, 0.9, 0.3]], |x| x);
        let arm = over(crate::NurbsLane::certified(), &flat, o, [1.0, 0.0, 0.0])
            .expect("a flat wall bounds its arm");
        assert_eq!(arm.length(), 1.0, "the reach");
        let bowed = wall::<f64>(
            3,
            &[o, o, o, [1.0, 0.0, 0.0], [1.0, 0.6, 0.4], [0.7, 0.9, 0.0]],
            |x| x,
        );
        assert!(
            over(crate::NurbsLane::certified(), &bowed, o, [1.0, 0.0, 0.0]).is_none(),
            "a cone's apex"
        );
    }

    /// **A wall collapsed at its far side reads an arm along its near
    /// one.** The wall runs from a point to an arc four metres off, one
    /// span cell, whose bound holds the collapsed side's vanishing normal:
    /// cut finer, the pieces beside the arc bound their bend. The arm is
    /// no longer than the arc's own radius of curvature toward its chord.
    /// Red where a cell with no bound is not cut.
    #[test]
    fn a_wall_collapsed_far_from_the_edge_reads_an_arm_there() {
        let o = [0.0; 3];
        let fan = wall::<f64>(
            3,
            &[o, o, o, [4.0, -0.5, 0.0], [4.0, 0.0, 0.5], [4.0, 0.5, 0.0]],
            |x| x,
        );
        let arm = over(
            crate::NurbsLane::certified(),
            &fan,
            [4.0, -0.5, 0.0],
            [4.0, 0.5, 0.0],
        )
        .expect("the pieces beside the arc bound their bend")
        .length();
        // The arc `(4, s − ½, s(1 − s))` bends at `2` at its crown.
        assert!(arm > 0.01 && arm <= 0.5, "{arm}");
    }

    /// The first wall of a square lofted through a trapezoid to the square
    /// turned a quarter by its corners' order, ruled in `u` and quadratic
    /// in `v`, its middle section interpolated at `v = m`.
    fn quarter_turned<T: geom_core::Decide>(
        m: f64,
        at: impl Fn(f64) -> T,
    ) -> geom::NurbsSurface<T> {
        let low = [[-1.0, -1.0, 0.0], [1.0, -1.0, 0.0]];
        let middle = [[-1.375, -1.0, 1.0], [1.375, -1.0, 1.0]];
        let top = [[1.0, -1.0, 2.0], [1.0, 1.0, 2.0]];
        let mut net = Vec::new();
        for c in 0..2 {
            let through = |k: usize| {
                (middle[c][k] - (1.0 - m).powi(2) * low[c][k] - m * m * top[c][k])
                    / (2.0 * m * (1.0 - m))
            };
            net.extend([low[c], [0, 1, 2].map(through), top[c]]);
        }
        wall::<T>(3, &net, at)
    }

    /// **A wall that bends hard at its rim reads an arm there.** The top
    /// rim's arm on [`quarter_turned`] is no longer than the wall's least
    /// radius of curvature along the rim, and no shorter than a tenth of
    /// it. At `m = 0.3078`, near the skin's chord-length station, the rows'
    /// `v` partials reverse across the wall and nearly lie in its rim, so
    /// it bends to a radius near a millimetre there, its normal nowhere
    /// zero. At `m = 0.7` it bends so at its other rim, and the top's arm
    /// is not that rim's. Held in boxes of rounding's width, as an
    /// `Interval` loft holds it, it reads the same arm. Red where a normal's
    /// floor is read along its mean direction alone, which reads none over
    /// a piece it turns across; where a second form's entry is not held to
    /// its own vector's length; and where a span cell whose own bound lets
    /// the normal turn a whole turn is not cut.
    #[test]
    fn a_wall_that_bends_hard_at_its_rim_reads_an_arm_there() {
        for m in [0.3078, 0.7] {
            let chart = quarter_turned::<f64>(m, |x| x);
            let arm = over(
                crate::NurbsLane::certified(),
                &chart,
                [1.0, -1.0, 2.0],
                [1.0, 1.0, 2.0],
            )
            .expect("the wall's normal vanishes nowhere")
            .length();
            let least = (0..=1000)
                .map(|k| {
                    let jet = chart.ders(f64::from(k) / 1000.0, 1.0);
                    1.0 / crate::shape_operator::max_principal_curvature(&jet)
                })
                .fold(f64::INFINITY, f64::min);
            assert!(
                arm <= least && arm >= 0.1 * least,
                "m = {m}: {arm} against the wall's least radius {least}"
            );
            let round = |x| Interval::from_bounds(x - 1e-15, x + 1e-15);
            let boxed = over(
                crate::NurbsLane::certified(),
                &quarter_turned(m, round),
                [1.0, -1.0, 2.0],
                [1.0, 1.0, 2.0],
            )
            .expect("the boxed wall's arm")
            .length()
            .lo();
            assert!(
                boxed <= arm * (1.0 + 1e-6) && boxed >= 0.9 * arm,
                "m = {m}: {boxed} in boxes of rounding's width, {arm} in points"
            );
        }
    }

    /// **At an enclosure the arm bounds every member's from below.** A bent
    /// sheet a tenth of a metre wide climbs away from an edge half a metre
    /// under its low corner, its control points boxes of half-width `h`:
    /// the bend is tighter than the edge is far, so an arm is the distance
    /// to it. At each `h` the arm is read, and is no longer than the arm
    /// of the member moved bodily down to the bottom of its boxes. Red
    /// where wide boxes are not read, and where a cell is counted at its
    /// distance from the chart of their centres.
    #[test]
    fn an_enclosures_arm_bounds_every_members() {
        let net: Vec<[f64; 3]> = (0..9)
            .map(|k| {
                let (i, j) = (f64::from(k / 3), f64::from(k % 3));
                let bump = if k == 4 { 0.03 } else { 0.0 };
                [0.05 * i + bump, 0.05 * j + bump, 0.05 * (i + j)]
            })
            .collect();
        for h in [1e-9, 1e-3, 1e-2] {
            let boxes = wall::<Interval>(3, &net, |x| Interval::from_bounds(x - h, x + h));
            let (a, b) = ([-0.005, 0.0, -0.5], [0.005, 0.0, -0.5]);
            let arm = over(crate::NurbsLane::certified(), &boxes, a, b)
                .unwrap_or_else(|| panic!("h = {h}: a boxed sheet bounds its arm"))
                .length()
                .lo();
            let lowest: Vec<_> = net.iter().map(|&[x, y, z]| [x, y, z - h]).collect();
            let member = wall::<f64>(3, &lowest, |x| x);
            let own = over(crate::NurbsLane::certified(), &member, a, b)
                .expect("the member's arm")
                .length();
            assert!(
                own < 0.5,
                "h = {h}: the member's arm is its distance: {own}"
            );
            assert!(arm <= own, "h = {h}: {arm} over the member's {own}");
        }
    }

    /// **At an enclosure the arm is no longer than its tightest member
    /// bends.** A flat tenth of a metre of sheet, its control points boxes
    /// of half-width `h`, read across its middle: the member with its
    /// middle point raised by `h` and the others lowered bends there
    /// tightest. Where an arm is read it is no longer. Red where a cell's
    /// bend is bounded over the chart of the boxes' centres, which is flat.
    #[test]
    fn an_enclosures_arm_is_no_longer_than_its_tightest_member_bends() {
        let net: Vec<[f64; 3]> = (0..9)
            .map(|k| [0.05 * f64::from(k / 3), 0.05 * f64::from(k % 3), 0.0])
            .collect();
        let (a, b) = ([0.04, 0.05, 0.0], [0.06, 0.05, 0.0]);
        let mut any = false;
        for h in [1e-4, 1e-3, 5e-3, 1e-2] {
            let boxes = wall::<Interval>(3, &net, |x| Interval::from_bounds(x - h, x + h));
            let Some(arm) = over(crate::NurbsLane::certified(), &boxes, a, b) else {
                continue;
            };
            any = true;
            let mut member = net.clone();
            for (k, q) in member.iter_mut().enumerate() {
                q[2] = if k == 4 { h } else { -h };
            }
            let jet = wall::<f64>(3, &member, |x| x).ders(0.5, 0.5);
            let bend = 1.0 / crate::shape_operator::max_principal_curvature(&jet);
            let arm = arm.length().lo();
            assert!(arm <= bend, "h = {h}: {arm} over the member's {bend}");
        }
        assert!(any, "no box reads an arm");
    }

    /// **Equal wide boxes are not one point**: the flat collapsed wall held
    /// in boxes a millionth wide, its corner's boxes equal, reads no arm at
    /// the corner, since a member's own points need not coincide; held in
    /// points it reads the reach at `Interval` too. Red where a net is told
    /// flat by its boxes, equal or centred.
    #[test]
    fn equal_wide_boxes_are_not_read_as_a_flat_wall() {
        let o = [0.0; 3];
        let net = [o, o, [1.0, 0.0, 0.0], [0.7, 0.9, 0.3]];
        let point = wall::<Interval>(2, &net, Interval::from_f64);
        let read = over(crate::NurbsLane::certified(), &point, o, [1.0, 0.0, 0.0])
            .expect("points held at Interval");
        assert!(read.length().lo() >= 1.0, "the reach: {:?}", read.length());
        let boxed = wall::<Interval>(2, &net, |x| Interval::from_bounds(x - 1e-6, x + 1e-6));
        assert!(over(crate::NurbsLane::certified(), &boxed, o, [1.0, 0.0, 0.0]).is_none());
    }

    /// The chart whose net is a flat 3 × 3 grid of side `0.2` about
    /// `(10, 0, 0)`, its middle control point pressed `0.2` down.
    fn dented() -> geom::NurbsSurface<f64> {
        let kv = || {
            geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap()
        };
        let control = (0..3)
            .flat_map(|i| {
                (0..3).map(move |j| {
                    let (u, v) = (f64::from(i) - 1.0, f64::from(j) - 1.0);
                    let z = if i == 1 && j == 1 { -0.2 } else { 0.0 };
                    Point3::new(10.0 + 0.1 * u, 0.1 * v, z)
                })
            })
            .collect();
        geom::NurbsSurface::new(kv(), kv(), control, vec![1.0; 9]).unwrap()
    }

    /// **An arm read from brackets bounds every member's from below**: over
    /// a box of points and a bracket of reaches the arm is no longer than
    /// the one read at each point and reach in them. Two boxes, each red
    /// for its own reading taken inward: far from the dent, where the arm
    /// is the reach, a bracket `[0.5, 2]` read at its high end answers `2`;
    /// and a box `1.6` long that ends `0.3` short of the dent, read at its
    /// middle with no slack, misses the bend its near end reaches.
    #[test]
    fn an_arm_read_from_brackets_is_no_longer_than_any_members() {
        let cells = crate::ChartArmCells::at_own_count(&dented().included()).unwrap();
        let point = |x: f64| hull((x, x));
        for (x, reach) in [((0.0, 0.2), (0.5, 2.0)), ((8.0, 9.6), (3.0, 3.0))] {
            let arm = cells
                .arm_outward([hull(x), point(0.0), point(0.0)], 0.0, hull(reach))
                .expect("the cells bound an arm");
            assert!(arm > 0.0, "a positive bound: {arm}");
            for (i, j) in (0..=8).flat_map(|i| (0..=8).map(move |j| (i, j))) {
                let at = |(lo, hi): (f64, f64), k: i32| lo + (hi - lo) * f64::from(k) / 8.0;
                let member = cells
                    .arm(Point3::new(at(x, i), 0.0, 0.0), at(reach, j))
                    .expect("a member's arm");
                assert!(
                    arm <= member,
                    "x in {x:?}, reach in {reach:?}: {arm} is longer than {member} at \
                     x = {}, reach {}",
                    at(x, i),
                    at(reach, j)
                );
            }
        }
    }

    /// **A bracket of one number is that number**: the arm read outward
    /// from points is [`crate::ChartArmCells::arm_within`]'s own, bit for
    /// bit, so a point scalar's arm does not know of brackets.
    #[test]
    fn an_arm_read_from_points_is_the_arm_at_them() {
        let cells = crate::ChartArmCells::at_own_count(&dented().included()).unwrap();
        for (x, slack, reach) in [(0.1, 0.0, 0.7), (9.3, 0.1, 3.0), (9.7, 0.0, 0.2)] {
            assert_eq!(
                cells.arm_outward(
                    [x, 0.3, 0.0].map(|c| hull((c, c))),
                    slack,
                    hull((reach, reach))
                ),
                cells.arm_within(Point3::new(x, 0.3, 0.0), slack, reach),
                "x = {x}"
            );
        }
    }

    /// **A reach one rounding wide is read**: `√2` at `Interval` is two
    /// neighbouring numbers, and an edge's middle computed there is as
    /// wide. The arm over the edge and the arm at a point are each no
    /// longer than `f64`'s and within a rounding of it. Red where the
    /// reach, or the point, is read only as one number: no arm at all.
    #[test]
    fn a_reach_one_rounding_wide_reads_the_arm_f64_reads() {
        fn over<T: geom_core::Decide>(lane: impl crate::NurbsLaneOf<T>) -> [f64; 2] {
            let c = T::from_f64;
            let chart = dented().fixture_at(c);
            let edge = Curve3::line(
                Point3::new(0.1, 0.0, 0.5),
                geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
            )
            .fixture_at(geom_core::lift::Embed);
            let reach = Lever::curvature_radius(c(2.0).sqrt());
            let third = c(1.0) / c(3.0);
            [
                super::chart_arm_over(
                    (lane.arm_reader(), FINEST),
                    &chart,
                    &edge,
                    (c(0.0), third),
                    reach,
                )
                .arm
                .expect("an edge's arm")
                .length(),
                super::chart_curvature_arm(Some(lane), &chart, edge.eval(third), reach)
                    .expect("a point's arm")
                    .length(),
            ]
        }
        let wide = Interval::from_f64(2.0).sqrt();
        assert!(wide.lo() < wide.hi(), "the premise: √2 is no one number");
        let at_f64 = over::<f64>(crate::NurbsLane::certified());
        let boxed = over::<Interval>(crate::NurbsLane::certified());
        for (what, at_f64, boxed) in [
            ("the edge", at_f64[0], boxed[0]),
            ("the point", at_f64[1], boxed[1]),
        ] {
            assert!(
                boxed <= at_f64 && boxed >= at_f64 * (1.0 - 1e-12),
                "{what}: {boxed:?} against f64's {at_f64}"
            );
        }
    }

    /// **A wide box keeps the slack it is handed, and its whole diagonal.**
    /// The dent bends the chart near `x = 10`; each box ends short of it,
    /// so what the box's reading leaves out is what its nearest member
    /// sees. Red where a wide box drops the slack handed in, and where its
    /// half-diagonal is read as its longest half-side.
    #[test]
    fn a_wide_box_keeps_its_slack_and_its_diagonal() {
        let cells = crate::ChartArmCells::at_own_count(&dented().included()).unwrap();
        let point = (0.0, 0.0);
        for (what, p, slack) in [
            ("the slack handed in", [(8.0, 9.6), point, point], 0.2),
            ("the diagonal", [(8.0, 9.6), (0.0, 1.6), point], 0.0),
        ] {
            let arm = cells
                .arm_outward(p.map(hull), slack, hull((3.0, 3.0)))
                .expect("an arm");
            let near = cells
                .arm_within(Point3::new(9.6, 0.0, 0.0), slack, 3.0)
                .expect("a member's arm");
            assert!(arm <= near, "{what}: {arm} is longer than {near}");
        }
    }

    /// **An edge's wide end is read at its farthest.** Red where the
    /// carrier's length to its farther end is read at its bracket's lower
    /// end.
    #[test]
    fn an_edges_wide_end_is_read_at_its_farthest() {
        let edge = Curve3::line(
            Point3::new(9.0, 0.0, 0.0),
            geom::stated_direction(Vec3::new(1.0, 0.0, 0.0)),
        );
        let i = |x: f64| Interval::from_bounds(x, x);
        let boxed = super::chart_arm_over(
            (
                crate::NurbsLaneOf::arm_reader(crate::NurbsLane::<Interval>::certified()),
                FINEST,
            ),
            &dented().fixture_at(i),
            &edge.fixture_at(geom_core::lift::Embed),
            (i(0.0), Interval::from_bounds(0.1, 0.7)),
            Lever::curvature_radius(i(3.0)),
        )
        .arm
        .expect("an arm")
        .length();
        let member = super::chart_arm_over(
            (
                crate::NurbsLaneOf::arm_reader(crate::NurbsLane::<f64>::certified()),
                FINEST,
            ),
            &dented(),
            &edge,
            (0.0, 0.7),
            Lever::curvature_radius(3.0),
        )
        .arm
        .expect("a member's arm")
        .length();
        assert!(
            geom_core::test_support::RawEnds::hi(boxed) <= member,
            "{boxed:?} is longer than the member's {member}"
        );
    }

    /// **A poisoned question is refused as one, on any chart, before the
    /// chart is bounded**: the lane's own door, on a chart its patch bound
    /// refuses (an integral crease). Red where the door bounds the chart
    /// first, which answers `PatchBound` to an unbounded point. A negative
    /// slack is refused at the cells' door, on a wide box as on a point.
    #[test]
    fn a_poisoned_question_is_refused_before_the_chart() {
        use crate::ChartArmRefusal::{PatchBound, Poisoned};
        let creased = {
            let ku = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 0.5, 1.0, 1.0], 1);
            let kv = geom_core::spline::KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1);
            let control = [(0.0, 0.0), (0.5, 0.5), (1.0, 0.0)]
                .iter()
                .flat_map(|&(x, z)| [0.0, 1.0].map(|y| Point3::new(x, y, z)))
                .collect();
            geom::NurbsSurface::new(ku.unwrap(), kv.unwrap(), control, vec![1.0; 6]).unwrap()
        };
        let lane = crate::NurbsLane::<f64>::certified();
        let at = |x: f64, reach: f64| lane.chart_arm(&creased, Point3::new(x, 0.0, 0.0), reach);
        assert_eq!(at(0.0, 1.0), Err(PatchBound), "the chart's own refusal");
        for (x, reach) in [(f64::NAN, 1.0), (f64::INFINITY, 1.0), (0.0, f64::NAN)] {
            assert_eq!(at(x, reach), Err(Poisoned), "x = {x}, reach {reach}");
        }
        let cells = crate::ChartArmCells::at_own_count(&dented().included()).unwrap();
        let zero = hull((0.0, 0.0));
        for x in [zero, hull((0.0, 0.2))] {
            let got = cells.arm_outward([x, zero, zero], -0.1, hull((1.0, 1.0)));
            assert_eq!(got, Err(Poisoned), "a negative slack, {x:?}");
        }
        let anywhere = cells.arm_outward([zero; 3], 0.0, hull((0.5, f64::INFINITY)));
        assert_eq!(anywhere, Ok(0.5), "a reach with no upper end");
    }

    /// The unit-wide strip `x ∈ [0, 2]` in `z = 0`, rational, with a crease
    /// at `x = 1` (a double knot at degree 2).
    fn creased() -> geom::NurbsSurface<f64> {
        let kv = geom_core::spline::KnotVector::clamped;
        let ku = kv(vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0], 2).unwrap();
        let along = [(0.0, 1.0), (0.5, 2.0), (1.0, 1.0), (1.5, 2.0), (2.0, 1.0)];
        let control = along
            .iter()
            .flat_map(|&(x, _)| [0.0, 1.0].map(|y| Point3::new(x, y, 0.0)))
            .collect();
        let weights = along.iter().flat_map(|&(_, w)| [w, w]).collect();
        geom::NurbsSurface::new(
            ku,
            kv(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap(),
            control,
            weights,
        )
        .unwrap()
    }

    /// **A crease within the reach's upper end refuses, on the end itself
    /// and at `∞`**: the least reach at which a point's arm refuses, found
    /// to the last bit, is refused as a bracket's upper end too, and one
    /// number less is read; and a bracket with no upper end takes in the
    /// crease wherever it is. Red where the walk stops one number short of
    /// the upper end, and where an upper end of `∞` is walked to the lower
    /// one.
    #[test]
    fn a_crease_on_the_reachs_upper_end_or_under_infinity_refuses() {
        use crate::ChartArmRefusal::CreaseWithinReach;
        let cells = crate::ChartArmCells::at_own_count(&creased().included()).unwrap();
        let p = [-1.0, 0.5, 0.0];
        let at = |reach: f64| cells.arm_within(Point3::new(p[0], p[1], p[2]), 0.0, reach);
        let (mut read, mut refused) = (0.5_f64, 4.0_f64);
        assert!(at(read).is_ok() && at(refused) == Err(CreaseWithinReach));
        while read.next_up() < refused {
            let middle =
                geom_core::mid_param(read, refused).clamp(read.next_up(), refused.next_down());
            match at(middle) {
                Ok(_) => read = middle,
                Err(why) => {
                    assert_eq!(why, CreaseWithinReach);
                    refused = middle;
                }
            }
        }
        let boxed = |hi: f64| cells.arm_outward(p.map(|x| hull((x, x))), 0.0, hull((0.5, hi)));
        assert_eq!(boxed(read), Ok(0.5), "short of the crease");
        assert_eq!(boxed(refused), Err(CreaseWithinReach), "on the upper end");
        assert_eq!(boxed(f64::INFINITY), Err(CreaseWithinReach), "no upper end");
    }

    /// **A reach that may be no length reads no arm**: its lower end zero
    /// or negative. Red where the arm cut at the lower end is answered
    /// whatever its sign.
    #[test]
    fn a_reach_that_may_be_no_length_reads_no_arm() {
        let cells = crate::ChartArmCells::at_own_count(&dented().included()).unwrap();
        for lo in [0.0, -1.0] {
            let got = cells.arm_outward([hull((0.0, 0.0)); 3], 0.0, hull((lo, 1.0)));
            assert_eq!(got, Err(crate::ChartArmRefusal::Unbounded), "from {lo}");
        }
    }

    /// **An elliptic wall's arm at a point is its chart's rate there**, and
    /// over a stretch the two semi-axes hold it from either side, each
    /// attained: at the flat side the longer and at the sharp end the
    /// shorter.
    ///
    /// Mutants: the point's distance from the axis for the rate; either
    /// bound the other semi-axis.
    #[test]
    fn an_elliptic_walls_arm_is_its_charts_rate_between_the_semi_axes() {
        for (a, b) in [(10.0, 1.0), (0.3, 3.0)] {
            let wall = super::Surface::EllipticCylinder {
                frame: geom::Frame::new(
                    Point3::new(0.3, -0.2, 0.1),
                    Vec3::unit_z(),
                    Vec3::unit_x(),
                ),
                section: geom::SectionAxes::fixture(a, b, geom_core::Tol::witness()),
            };
            let ruling = Curve3::line(wall.eval(0.4, 0.0), geom_core::UnitVec3::exact_z());
            let (lo, hi) = super::arms_along(&wall, &ruling, (0.0, 1.0)).expect("two arms");
            let arms: Vec<f64> = (0..64)
                .map(|i| {
                    let u = f64::from(i) * core::f64::consts::TAU / 64.0;
                    let arm = super::curvature_lever_arm(&wall, wall.eval(u, 0.7)).length();
                    let rate = wall.deriv_u(u, 0.7).norm();
                    assert!((arm - rate).abs() < 1e-12 * rate, "{arm} against {rate}");
                    arm
                })
                .collect();
            let least = arms.iter().copied().fold(f64::INFINITY, f64::min);
            let most = arms.iter().copied().fold(0.0, f64::max);
            assert!((lo.length() - least).abs() < 1e-12, "{lo:?}, {least}");
            assert!((hi.length() - most).abs() < 1e-12, "{hi:?}, {most}");
        }
    }
}
