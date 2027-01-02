//! **An interior loop, cut in.**
//!
//! The section certificate refuses a pair whose section has a component
//! inside both faces with no event on it (R-loop): the join cuts only
//! along what the crossing layer saw, so the loop would go unbuilt. On
//! the crossings path the interior-loop guard ([`super::guard_refusal`])
//! raises it, and on the no-crossings path the section pass
//! ([`super::section_extent_pass`]). Where a face of the pair is on a
//! sphere, the loop is the no-crossings path's trimmed escape in another
//! place: the sphere face is cut along a meridian of its own chart the
//! loop crosses ([`super::SphereCutIn`], [`super::apply_cut_ins`]), and
//! the pipeline re-enters once. The re-entered crossing layer meets the
//! loop where it crosses the cut ([`super::Pass::CutIn`]), and the
//! output stage closes the cut ([`super::super::slit`], closing a cut).
//!
//! Against a plane or a sphere the loop is the carriers' one circle.
//! Against a torus, a cylinder of either section or a cone it is the march's one loop, and
//! the cut runs along the meridian through the sum of its carrier's net's
//! points about the sphere's centre, where the cut-in reads the loop off
//! its tube ([`super::CutSection::Loop`]). A face on a spheroid is cut
//! so across a plane's section alone, read on the sphere that
//! [`geom::ToSphere`] maps it to. A pair with no
//! sphere face (two tori, a torus and a cylinder) takes no cut: a torus or
//! cylinder face is not simply connected, so a cut of it need not glue
//! back, and the cut-in reads only a sphere's meridians, so it cuts no
//! cone face either; the refusal stands.
//!
//! A refusing pair of any other kind, or of any other refusal, keeps its
//! refusal for the whole op, and so does a cut-in that cannot be made:
//! the pipeline goes on, and the refusal is raised as it would have
//! been. A decision of the cut-in's own that its band cannot read
//! escalates as itself.

use std::collections::BTreeSet;

use geom_core::decision::Escalation;
use geom_core::k_stats::asked_bare;
use geom_core::{Band, Decide, Margin, Point3, Real, Sign, Vec3};

use super::super::refusal_routes::AskedReading;
use super::super::section_cert::Refusal as SectionRefusal;
use super::super::section_table::SectionTable;
use super::super::{BooleanDecision, SettledPair, SphereQuestion};
use super::{CutSection, PairOutcome, SphereCutIn};
use crate::body::Body;
use crate::entity::FaceKey;
use crate::props::AtRestPolicy;
use crate::validate::decide;
use crate::{BooleanError, Operand};

geom_core::decisions! {
    /// How a section interior to a face is cut open to its boundary.
    pub enum InteriorCutRead {
        /// A meridian is parallel to a section's plane.
        MeridianSectionParallel,
        /// A meridian stands off a section's plane.
        MeridianSectionOffset,
        /// A cut runs along a meridian.
        Meridian,
        /// A section's plane holds the axis.
        SectionMeridian,
        /// A meridian crosses the section.
        MeridianCrosses,
        /// Which half of a circle a crossing is on.
        Half,
        /// Which half a loop is on.
        LoopHalf,
        /// Which side of the tube a loop is on.
        LoopSide,
        /// A loop stands off the tube in height.
        LoopHeight,
        /// A loop crosses the meridian, asked of both sides together.
        LoopCrosses,
        /// Which side an end of an edge's region is on.
        EdgeEnd,
        /// An edge of the face stands clear of the cut, asked of every side
        /// together.
        EdgeClear,
    }
}

impl crate::boolean::refusal_routes::OneQuestion for InteriorCutRead {
    fn question(self) -> BooleanDecision {
        match self {
            Self::MeridianSectionParallel
            | Self::MeridianSectionOffset
            | Self::Meridian
            | Self::SectionMeridian
            | Self::MeridianCrosses
            | Self::Half
            | Self::LoopHalf
            | Self::LoopSide
            | Self::LoopHeight
            | Self::LoopCrosses
            | Self::EdgeEnd
            | Self::EdgeClear => BooleanDecision::Sphere(SphereQuestion::CutIn),
        }
    }
}

/// One of this file's readings that did not decide.
type Undecided = Escalation<InteriorCutRead>;

/// **The cut-ins the refusing pairs ask for**, or `None` where one of
/// them is not an R-loop with a sphere face, or its loop is not read:
/// the refusal then stands. Two spheres cut both faces, so the circle
/// lands as chords on both, as the extent scan cuts a crossing pair.
///
/// # Errors
///
/// None of its own; a sphere pair's circle refuses as the extent scan's
/// does ([`super::sphere_pair_cut`]).
pub(super) fn cut_ins<T: Decide + AtRestPolicy>(
    a: &Body<T>,
    b: &Body<T>,
    pairs: &[PairOutcome],
    sections: &SectionTable<T>,
    band: Band,
) -> Result<Option<Vec<SphereCutIn<T>>>, BooleanError> {
    let mut out = Vec::new();
    for p in pairs {
        match p.verdict {
            Ok(_) => continue,
            Err(SectionRefusal::Loop) => {}
            Err(_) => return Ok(None),
        }
        let sa = a.proven_face(p.a_face).expect_described();
        let sb = b.proven_face(p.b_face).expect_described();
        // The ball the table read the pair over, once for the pair: a
        // sphere pair reads its region's ball alone, to list a tangent
        // locus.
        let region = sections.pair_ball((a, p.a_face), (b, p.b_face));
        let mut any = false;
        for (operand, face, x, y) in [
            (Operand::A, p.a_face, sa, (p.b_face, sb)),
            (Operand::B, p.b_face, sb, (p.a_face, sa)),
        ] {
            if !matches!(
                x,
                geom::Surface::Sphere { .. } | geom::Surface::Spheroid { .. }
            ) {
                continue;
            }
            // question-mark: not-a-search — cut_in over every refusing pair; each pair's sphere
            // faces all cut or none.
            let Some(cut) = cut_in((operand, face), x, y, region, band)? else {
                return Ok(None);
            };
            out.push(cut);
            any = true;
        }
        if !any {
            return Ok(None);
        }
    }
    Ok((!out.is_empty()).then_some(out))
}

/// The cut-in of `operand`'s `face` on the sphere or spheroid `x` across its section
/// with `y`, the partner's face and surface; `None` for a plane the ball is not read crossing, a loop
/// [`loop_cut_in`] does not read, or a spheroid's section with a curved
/// partner.
fn cut_in<T: Decide + AtRestPolicy>(
    (operand, face): (Operand, FaceKey),
    x: &geom::Surface<T>,
    (y_face, y): (FaceKey, &geom::Surface<T>),
    region: Option<geom_brep::ExtentBall<T>>,
    band: Band,
) -> Result<Option<SphereCutIn<T>>, BooleanError> {
    let (frame, radius) = match (x, y) {
        (&geom::Surface::Sphere { frame, radius }, _) => (frame, radius),
        (&geom::Surface::Spheroid { frame, radii }, &geom::Surface::Plane { frame: plane }) => {
            return super::plane_cut_of_spheroid((operand, face), frame, radii, plane, band);
        }
        _ => return Ok(None),
    };
    let center = frame.origin();
    Ok(match y {
        &geom::Surface::Plane { frame: plane } => {
            super::plane_cut_of_sphere((operand, face), center, radius.size(), plane, band)?
        }
        geom::Surface::Sphere { .. } => Some(super::sphere_pair_cut((operand, face), x, y, band)?),
        // The sphere face is the one cut, and the partner's face is not, so
        // its topology does not matter: a cone or an elliptic cylinder takes
        // the cut-in as a torus or a cylinder does, its loop read off its
        // march (`a_cone_with_a_ball_or_a_cone_in_every_order`,
        // `a_ball_and_a_ring_cross_a_leaned_post`).
        geom::Surface::Torus { .. }
        | geom::Surface::Cylinder { .. }
        | geom::Surface::EllipticCylinder { .. }
        | geom::Surface::Cone(_) => loop_cut_in(
            (operand, face),
            (center, radius.size()),
            x,
            (y_face, y),
            region,
            band,
        )?,
        _ => None,
    })
}

/// **The cut-in across the march's one loop** of the sphere `x` (centre
/// and radius) with the curved `y`: its meridian through the sum of the
/// loop's carrier's net's points about the centre, and the tube
/// [`super::apply_cut_ins`] reads the loop by. `None` where the section
/// is not one marched loop with a net and a tube, or the section or its
/// march refuses it: the pair's refusal then stands.
///
/// # Errors
///
/// A reading of the section or its march in band escalates as the
/// cut-in's own ([`SphereQuestion::CutIn`]); a cap that ran out reading
/// the section or marching it refuses as the pair's section
/// ([`super::spent_section`]); a section asked in the wrong
/// lane or with no region, and a march that desyncs, are kernel faults.
fn loop_cut_in<T: Decide + AtRestPolicy>(
    (operand, face): (Operand, FaceKey),
    (center, radius): (geom_core::Point3<T>, geom_core::Size<T>),
    x: &geom::Surface<T>,
    (y_face, y): (FaceKey, &geom::Surface<T>),
    region: Option<geom_brep::ExtentBall<T>>,
    band: Band,
) -> Result<Option<SphereCutIn<T>>, BooleanError> {
    // The certificate read the loop off a section of this pair, over its
    // own region and in the operands' order, so a cap this read runs out
    // of is not one the pair's refusal tells. It is read over the ball the
    // table read the pair over (`SectionTable::pair_ball`): the region the
    // pair's own faces can share (C3).
    let spent = |cap| {
        let (ours, theirs) = ((face, x.kind()), (y_face, y.kind()));
        match operand {
            Operand::A => super::spent_section(ours, theirs, cap),
            Operand::B => super::spent_section(theirs, ours, cap),
        }
    };
    let section = match geom_brep::pair_section(x, y, region, None::<geom_core::NoLane>, band) {
        Ok(geom_brep::SectionRead::Built(section)) => section,
        Err(geom_brep::SectionError::Escalated(margin)) => {
            return Err(AskedReading::of_cut_in_section(&margin).raise());
        }
        // The cut-in asks the pair it was handed, over the ball the
        // table read it over: a lane or region it was not handed is its own defect.
        Err(geom_brep::SectionError::WrongLane { .. }) => {
            return Err(BooleanError::ClassificationInvariant {
                what: "cut-in: the loop's section was asked in a lane not the pair's",
            });
        }
        Err(geom_brep::SectionError::NoRegion { .. }) => {
            return Err(BooleanError::ClassificationInvariant {
                what: "cut-in: the loop's section was asked with no region to read it over",
            });
        }
        Err(geom_brep::SectionError::Spent(cap)) => return Err(spent(cap)),
        Ok(geom_brep::SectionRead::Elsewhere(_))
        | Err(
            geom_brep::SectionError::ApexStandOff(_)
            | geom_brep::SectionError::DegenerateOperand { .. }
            | geom_brep::SectionError::ConeAtTheBand { .. }
            | geom_brep::SectionError::CoincidentSurfaces
            | geom_brep::SectionError::RoutesToGeneralRung { .. }
            | geom_brep::SectionError::Carrier(_)
            | geom_brep::SectionError::Size { .. }
            | geom_brep::SectionError::Spiric(_)
            | geom_brep::SectionError::Pinched { .. }
            | geom_brep::SectionError::Unordered { .. }
            | geom_brep::SectionError::NoMarch { .. }
            | geom_brep::SectionError::Unaccounted { .. },
        ) => return Ok(None),
    };
    let carried = match section.carry(T::ssi_lane(), band) {
        Ok(carried) => carried,
        Err(geom_brep::CarryError::Escalated(margin)) => {
            return Err(AskedReading::of_cut_in_carry(&margin).raise());
        }
        Err(geom_brep::CarryError::Desync(what)) => {
            return Err(BooleanError::ClassificationInvariant { what });
        }
        Err(e @ geom_brep::CarryError::Refused(_)) => {
            return e.ran_out().map_or(Ok(None), |cap| Err(spent(cap)));
        }
    };
    let [component] = carried.components() else {
        return Ok(None);
    };
    let Some(net) = component.carrier().whole_net() else {
        return Ok(None);
    };
    if component.runs.is_empty() || net.control().is_empty() || !component.closed() {
        return Ok(None);
    }
    // The loop's mean from the centre, `∫ (C − c) dt`, up to the degree
    // plus one: a control point's share is its basis function's integral,
    // the width of the function's support, so knots that crowd where the
    // loop bends do not pull the direction there.
    let (knots, order) = (net.knot_values().values(), net.knot_values().degree() + 1);
    let supports = knots.iter().zip(knots.iter().skip(order));
    let toward = (net.control().iter().zip(supports))
        .fold(geom_core::Vec3::zero(), |acc, (&q, (&from, &to))| {
            acc + (q - center) * (to - from)
        });
    Ok(Some(SphereCutIn {
        operand,
        face,
        center,
        radius,
        section: CutSection::Loop {
            toward,
            tube: component.runs.iter().map(|r| (r.lo, r.hi)).collect(),
        },
        meridian: None,
        clear_of: Vec::new(),
        turn: 1,
    }))
}

/// **The meridian planes a circle's cut-in may run in.** Any meridian will do
/// that crosses the circle and meets nothing between the two crossings: the
/// closing deletes the cut again. Which are tried is today's means: these
/// turns, each the tangent of its angle about the sphere's axis from the plane
/// through the circle's centre direction, in this order ([`closing_meridians`],
/// [`super::apply_cut_ins`]). The first nine are the same turns
/// whatever the circle; the rest run at quarters of its half-width, `half` the
/// tangent of the turn to its foot's distance at its rim, so a small circle has
/// some too.
fn meridian_turns<T: Real>(half: T) -> [T; MERIDIANS] {
    [
        T::from_f64(0.0),
        T::from_f64(0.125),
        T::from_f64(-0.125),
        T::from_f64(0.25),
        T::from_f64(-0.25),
        T::from_f64(0.375),
        T::from_f64(-0.375),
        T::from_f64(0.5),
        T::from_f64(-0.5),
        half * T::from_f64(0.25),
        half * T::from_f64(-0.25),
        half * T::from_f64(0.5),
        half * T::from_f64(-0.5),
        half * T::from_f64(0.75),
        half * T::from_f64(-0.75),
    ]
}

/// How many meridians there are to try ([`meridian_turns`]).
// work-bound: cap — where none of them takes the cut, the op refuses as the circle's own does
const MERIDIANS: usize = 15;

/// The normal of the plane at the turn `at` ([`meridian_turns`]) from the
/// circle's own, whose normal is `k0`, about the unit `axis`, for a circle of
/// radius `rho`.
fn turned_normal<T: Real>(k0: Vec3<T>, axis: Vec3<T>, rho: T, at: usize) -> Vec3<T> {
    k0 + axis.cross(k0) * meridian_turns(rho / k0.norm())[at]
}

/// How many meridians are left to turn `cut` to after its first: none for a
/// marched loop, whose tube is read along its own alone.
pub(super) fn turns_left<T: Real>(cut: &SphereCutIn<T>) -> usize {
    match cut.section {
        CutSection::Circle { .. } => MERIDIANS.saturating_sub(cut.turn),
        CutSection::Loop { .. } => 0,
    }
}

/// **The normal of the meridian `cut` is turned to**, the `at`-th left
/// ([`turns_left`]); `None` where it decidedly misses the circle, or lies in a
/// plane the cut stands clear of ([`meridian_reads`]).
///
/// **On a spheroid the circle is its image's** ([`geom::ToSphere`]), and a turn
/// found there is the body's own at every ratio:
/// - The map scales along the axis by one factor and square to it by another,
///   alike in every direction, so it takes each meridian half-plane to itself
///   and a normal `k`, which is square to the axis, along itself. The plane
///   turned to on the image is the plane that the body is cut by.
/// - It is linear, so the plane meets the section on the body where it meets
///   the circle on the image, and as often. It lengthens nothing, so two
///   crossings read apart there, or one read off the axis, are on the body by
///   as much or more.
/// - The turns are tangents of angles about the axis, and `half` is a ratio
///   of two lengths square to it, which the map scales alike.
///
/// # Errors
///
/// A reading of it in band.
pub(super) fn turned_meridian<T: Decide>(
    cut: &SphereCutIn<T>,
    at: usize,
    body: &Body<T>,
    band: Band,
) -> Result<Option<Vec3<T>>, Undecided> {
    let sign = |name: InteriorCutRead, m: T| decide(name, Margin::of(m), band);
    let (
        CutSection::Circle {
            foot,
            rho,
            normal,
            u_ref,
        },
        geom::Surface::Sphere { frame, .. } | geom::Surface::Spheroid { frame, .. },
    ) = (&cut.section, body.proven_face(cut.face).expect_described())
    else {
        return Ok(None);
    };
    let axis = frame.axis().normalize();
    let sphere = (cut.center, axis);
    let Some(k0) = circle_meridian(sphere, (*foot, *rho, *u_ref), sign)? else {
        return Ok(None);
    };
    let k = turned_normal(k0, axis, *rho, cut.turn + at);
    let clear = |k| off_sections(&cut.clear_of, cut.center, k, sign);
    meridian_reads(sphere, (*foot, *rho, *normal), k, &clear, sign)
}

/// **Whether the meridian plane on the unit normal `k`** through `center` **is
/// decidedly off every one of `planes`**: crossing it (`|n × k|` read apart from
/// zero), or parallel to it and decidedly off it.
fn off_sections<T: Decide>(
    planes: &[(Point3<T>, Vec3<T>)],
    center: Point3<T>,
    k: Vec3<T>,
    sign: impl Fn(InteriorCutRead, T) -> Result<Sign, Undecided>,
) -> Result<bool, Undecided> {
    for &(at, n) in planes {
        if sign(InteriorCutRead::MeridianSectionParallel, n.cross(k).norm())? == Sign::Zero
            && sign(InteriorCutRead::MeridianSectionOffset, n.dot(center - at))? == Sign::Zero
        {
            return Ok(false);
        }
    }
    Ok(true)
}

/// **The cut-ins with the meridians the output stage's closing holds
/// on** ([`super::super::slit::close_cuts`]), chosen before the op
/// re-enters on them, or `None` where none is held: the op then does not
/// cut in, and the guard's refusal stands. The closing reads no join
/// chord along a cut ([`super::cuts_in_result`]), so each cut's meridian
/// plane is chosen off every first-pass section on its face:
///
/// - **a circle's cut** runs in the first plane of [`meridian_turns`]
///   that meets the circle decidedly twice, leaves both crossings
///   decidedly on the cut's half-plane ([`meridian_chord`]), and is
///   decidedly off every first-pass section's plane on the face. A
///   first-pass section is read where the crossing layer met the cut face
///   (`events`): a partner plane's own plane, or a partner sphere's
///   radical plane. A partner settled on the cut face's own sphere
///   (`coincident`) is read by the planes of its boundary's circles. Any
///   other partner on a cut face (a cylinder, a cone, a torus), and such a
///   boundary's edge that is no circle, is not read, and the op does not
///   cut in. Where no turn clears
///   and one was read in band, the op escalates as that turn's reading;
///   only where every turn is decidedly blocked does it go on uncut;
/// - **a loop's cut** runs in its own meridian (through its net's sum,
///   [`loop_cut_in`]), off every first-pass section's plane on the face
///   as above, or the op does not cut in.
///
/// Each cut is also turned off every other cut-in circle's plane on the
/// face, and is expected never to be blocked there: a meridian plane holds
/// the axis, so a cut-in circle in one is a great circle through both
/// poles, and a candidate meets the cut's own circle twice on the sphere,
/// so on that great circle. Two cut-in circles on one face are disjoint
/// sections of the partner's faces, so at exactness no candidate lies in
/// another's plane. The check is kept because blocking is decided against
/// the band, where that argument does not reach.
///
/// Where a cut's piece parts a face bounded by section curves alone, the
/// closing decides which part keeps the outline itself
/// ([`super::super::slit::close_cuts`]): where it cannot, the op refuses
/// with [`BooleanError::CutOutlineUndecided`].
///
/// The meridians read the operands and the first pass, the same in
/// either operand order.
///
/// # Errors
///
/// [`BooleanError::Escalated`] where a circle's own meridian is read in
/// band, where no turn clears and one is read in band, and where a loop's
/// meridian, or a section plane against it, is read in band: a loop takes
/// no other meridian.
pub(super) fn closing_meridians<T: Decide + AtRestPolicy>(
    (a, b): (&Body<T>, &Body<T>),
    cut_ins: Vec<SphereCutIn<T>>,
    (events, coincident): (&BTreeSet<(FaceKey, FaceKey)>, &[SettledPair]),
    band: Band,
) -> Result<Option<Vec<SphereCutIn<T>>>, BooleanError> {
    let sign = |name: InteriorCutRead, m: T| decide(name, Margin::of(m), band);
    // Each cut-in's circle, by its face: another cut on that face must not
    // run along it either. At exactness no candidate lies in another
    // cut-in circle's plane (the doc above says why), so this is expected
    // never to block; it is read because blocking is decided against the
    // band, and a near-great circle through near-poles within the band of
    // a candidate is the case the exact argument does not close. A
    // mutation of it is equivalent at exactness (R2's M6, PR 7831).
    let circles: Vec<CutCircle<T>> = cut_ins
        .iter()
        .enumerate()
        .filter_map(|(index, c)| match c.section {
            CutSection::Circle { foot, normal, .. } => Some(CutCircle {
                index,
                at: (c.operand, c.face),
                foot,
                normal: normal.normalize(),
            }),
            CutSection::Loop { .. } => None,
        })
        .collect();
    let mut out = Vec::with_capacity(cut_ins.len());
    for (index, mut cut) in cut_ins.into_iter().enumerate() {
        let (holder, partner) = match cut.operand {
            Operand::A => (a, b),
            Operand::B => (b, a),
        };
        let (frame, radius) = match *holder.proven_face(cut.face).expect_described() {
            geom::Surface::Sphere { frame, radius } => (frame, Some(radius)),
            geom::Surface::Spheroid { frame, .. } => (frame, None),
            _ => {
                return Err(BooleanError::ClassificationInvariant {
                    what: "cut-in: the cut face is on no sphere and no spheroid",
                });
            }
        };
        let (center, axis) = (frame.origin(), frame.axis().normalize());
        // Each first-pass section's plane on the face, by a point of it
        // and its unit normal.
        let mut planes: Vec<(Point3<T>, Vec3<T>)> = Vec::new();
        for &(fa, fb) in events {
            let other = match cut.operand {
                Operand::A if fa == cut.face => fb,
                Operand::B if fb == cut.face => fa,
                _ => continue,
            };
            // A partner face on the cut face's own sphere crosses it nowhere,
            // and the two centres state no radical plane. It can end a section
            // on the cut face only along its boundary.
            if coincident.iter().any(|s| (s.a, s.b) == (fa, fb)) {
                for (_, curve) in crate::rim_wedge::face_boundary_arcs(partner, other) {
                    let Some(circle) = curve.carrier().as_circle() else {
                        return Ok(None);
                    };
                    let rim = crate::rim_wedge::Rim::of_circle(circle);
                    planes.push((rim.center(), rim.axis().get()));
                }
                continue;
            }
            let (at, normal) = match (partner.proven_face(other).expect_described(), radius) {
                (&geom::Surface::Plane { frame: plane }, _) => (plane.origin(), plane.axis()),
                (
                    &geom::Surface::Sphere {
                        frame: partner_frame,
                        radius: partner_radius,
                    },
                    Some(radius),
                ) => {
                    // The radical plane, square to the centre line.
                    let line = partner_frame.origin() - center;
                    let d2 = line.dot(line);
                    let t = (d2 + radius.get().powi(2) - partner_radius.get().powi(2)) / (d2 + d2);
                    (center + line * t, line)
                }
                _ => return Ok(None),
            };
            planes.push((at, normal.normalize()));
        }
        planes.extend(
            circles
                .iter()
                .filter(|c| c.index != index && c.at == (cut.operand, cut.face))
                .map(|c| (c.foot, c.normal)),
        );
        let clear = |k: Vec3<T>| off_sections(&planes, center, k, sign);
        match cut.section {
            CutSection::Circle {
                foot,
                rho,
                normal,
                u_ref,
            } => {
                let Some(k0) = circle_meridian((center, axis), (foot, rho, u_ref), sign)? else {
                    return Ok(None);
                };
                // The first turn that clears decidedly. Where none does, a
                // turn read in band escalates as itself: the cut is not
                // decided blocked there. Only where every turn is decidedly
                // blocked does the op go on uncut, to the guard's refusal.
                let mut in_band = None;
                let mut chosen = None;
                for at in 0..MERIDIANS {
                    let k = turned_normal(k0, axis, rho, at);
                    match meridian_reads((center, axis), (foot, rho, normal), k, &clear, sign) {
                        Ok(Some(k)) => {
                            chosen = Some((at, k));
                            break;
                        }
                        Ok(None) => {}
                        Err(undecided) => {
                            in_band.get_or_insert(undecided);
                        }
                    }
                }
                match (chosen, in_band) {
                    (Some((at, k)), _) => (cut.meridian, cut.turn) = (Some(k), at + 1),
                    (None, Some(undecided)) => return Err(undecided.into()),
                    (None, None) => return Ok(None),
                }
            }
            CutSection::Loop { toward, .. } => {
                let k = axis.cross(toward);
                if sign(InteriorCutRead::Meridian, k.norm())? != Sign::Positive {
                    return Ok(None);
                }
                if !clear(k.normalize())? {
                    return Ok(None);
                }
            }
        }
        cut.clear_of = planes;
        out.push(cut);
    }
    Ok(Some(out))
}

/// A cut-in's circle, by its place in the cut-ins and the operand face
/// it lies on ([`closing_meridians`]).
struct CutCircle<T: Real> {
    index: usize,
    at: (Operand, FaceKey),
    foot: Point3<T>,
    normal: Vec3<T>,
}

/// **The meridian plane on the normal `k` for a circle's cut**, `k`
/// itself where it is decidedly a direction, its chord of the circle
/// (`foot`, `rho`, `normal`) is read ([`meridian_chord`]), and it is
/// decidedly off every section plane (`off_sections`); `None` where one
/// of them is decidedly not so, and the reading's refusal where one is in
/// band.
fn meridian_reads<T: Decide>(
    (center, axis): (Point3<T>, Vec3<T>),
    circle: (Point3<T>, T, Vec3<T>),
    k: Vec3<T>,
    off_sections: &impl Fn(Vec3<T>) -> Result<bool, Undecided>,
    sign: impl Fn(InteriorCutRead, T) -> Result<Sign, Undecided>,
) -> Result<Option<Vec3<T>>, Undecided> {
    if sign(InteriorCutRead::Meridian, k.norm())? != Sign::Positive {
        return Ok(None);
    }
    let unit = k.normalize();
    if meridian_chord((center, axis), circle, unit, false, &sign)?.is_err() {
        return Ok(None);
    }
    Ok(off_sections(unit)?.then_some(k))
}

/// **A circle cut's own meridian normal**: `axis × (foot − center)`, the
/// plane through the circle's centre direction, or, where the foot is
/// decidedly on the polar axis, the plane through the circle's point
/// `foot + u_ref·ρ`. `None` where that too is decidedly no direction. The
/// one reading of it, by [`closing_meridians`]' turns and
/// [`super::apply_cut_ins`].
pub(super) fn circle_meridian<T: Decide>(
    (center, axis): (Point3<T>, Vec3<T>),
    (foot, rho, u_ref): (Point3<T>, T, Vec3<T>),
    sign: impl Fn(InteriorCutRead, T) -> Result<Sign, Undecided>,
) -> Result<Option<Vec3<T>>, Undecided> {
    let k = axis.cross(foot - center);
    if sign(InteriorCutRead::Meridian, k.norm())? != Sign::Zero {
        return Ok(Some(k));
    }
    let k = axis.cross(foot + u_ref * rho - center);
    Ok((sign(InteriorCutRead::Meridian, k.norm())? != Sign::Zero).then_some(k))
}

/// Why a meridian plane's chord of a cut circle is not read
/// ([`meridian_chord`]).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum ChordMiss {
    /// The circle lies in the meridian's plane, or decidedly may.
    InItsPlane,
    /// The plane is not read meeting the circle twice.
    NotTwice,
    /// A crossing is not read on the cut's half-plane `k × axis`: the
    /// circle holds a pole of the chart.
    OffHalf,
}

/// **The two points where the meridian plane on the unit normal `k`
/// crosses a cut circle** (`foot`, `rho`, `normal`) on the sphere about
/// `center`, each decidedly on the cut's half-plane `k × axis`: the one
/// reading of the cut's chord, by [`closing_meridians`]' turns and by
/// [`super::apply_cut_ins`], which builds the cut on it.
///
/// The chord lies across the circle along `e = (normal × k)/|normal × k|`,
/// at the foot's offset from the plane, `d`, taken back along the plane
/// normal's part in the circle's plane (`w`): its midpoint is
/// `foot − w·(d/|w|²)` and its half-length `√(ρ² − d²/|w|²)`.
/// `through_foot`: the plane is the circle's own meridian (`d = 0`), and
/// the chord is the diameter `foot ± ρ·e`, built as such.
pub(super) fn meridian_chord<T: Decide>(
    (center, axis): (Point3<T>, Vec3<T>),
    (foot, rho, normal): (Point3<T>, T, Vec3<T>),
    k: Vec3<T>,
    through_foot: bool,
    sign: impl Fn(InteriorCutRead, T) -> Result<Sign, Undecided>,
) -> Result<Result<[Point3<T>; 2], ChordMiss>, Undecided> {
    let across = normal.cross(k);
    if sign(InteriorCutRead::SectionMeridian, across.norm())? == Sign::Zero {
        return Ok(Err(ChordMiss::InItsPlane));
    }
    let e = across.normalize();
    let crossings = if through_foot {
        [foot - e * rho, foot + e * rho]
    } else {
        let d = k.dot(foot - center);
        let n = normal.normalize();
        let w = k - n * n.dot(k);
        let w2 = w.dot(w);
        let half2 = rho.powi(2) - d.powi(2) / w2;
        if sign(InteriorCutRead::MeridianCrosses, half2 / rho)? != Sign::Positive {
            return Ok(Err(ChordMiss::NotTwice));
        }
        let (mid, half) = (foot - w * (d / w2), half2.sqrt());
        [mid - e * half, mid + e * half]
    };
    let h = k.cross(axis);
    for p in crossings {
        if sign(InteriorCutRead::Half, h.dot(p - center))? != Sign::Positive {
            return Ok(Err(ChordMiss::OffHalf));
        }
    }
    Ok(Ok(crossings))
}

/// Each piece of a loop's tube ([`CutSection::Loop`]) along `along` from
/// `from`, read in the lane that marched it
/// ([`geom_brep::SsiLaneOf::extents_along`]); `None` at a scalar with no
/// march, which marched no loop.
pub(super) fn tube_along<T: AtRestPolicy>(
    tube: &[geom_brep::TubeBox],
    (from, along): (Point3<T>, Vec3<T>),
) -> Option<Vec<(f64, f64)>> {
    let lane = T::ssi_lane()?;
    Some(geom_brep::SsiLaneOf::extents_along(
        lane,
        (from, along),
        tube,
    ))
}

/// **The side every extent of `extents` takes**, each end decided by
/// `read`: `Zero` where two decide different sides, or where `extents` is
/// empty. Every end is needed, so the first reading that refuses is the
/// answer's.
fn common_side<E>(
    extents: &[(f64, f64)],
    mut read: impl FnMut(f64) -> Result<Sign, E>,
) -> Result<Sign, E> {
    let mut ends = extents.iter().flat_map(|&(lo, hi)| [lo, hi]);
    let Some(first) = ends.next() else {
        return Ok(Sign::Zero);
    };
    let first = read(first)?;
    for end in ends {
        if read(end)? != first {
            return Ok(Sign::Zero);
        }
    }
    Ok(first)
}

/// Why a loop's tube does not place a cut-in ([`read_loop_tube`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum LoopTubeRefusal {
    /// A piece of the tube is not read wholly inside the cut's half-plane.
    OffHalf,
    /// No piece is read wholly on one side of the meridian's plane.
    NoCrossing,
}

/// **Whether a loop's tube places a cut-in** along the half-meridian of
/// a sphere on `h`'s side of the meridian plane normal to `k`: every
/// piece in that half-plane holds the loop there, off the poles, and a
/// piece wholly on each side of the plane puts a point of the loop on
/// that side, so the loop crosses the half-meridian. The pieces are read
/// by their extents from the sphere's centre
/// ([`geom_brep::SsiLaneOf::extents_along`]), `along_h` and `along_k`.
///
/// Whether the loop crosses is one question
/// ([`InteriorCutRead::LoopCrosses`]): which pieces show it, and which
/// were read in band ahead of them, are on no record, and nothing here
/// goes on from them.
///
/// # Errors
///
/// A piece whose extent takes no one side of the half-plane's edge; the
/// crossing search's kept reading where no piece answers
/// ([`some_piece_wholly`]).
pub(super) fn read_loop_tube<T: Decide>(
    along_h: &[(f64, f64)],
    along_k: &[(f64, f64)],
    band: Band,
) -> Result<Result<(), LoopTubeRefusal>, Undecided> {
    let extent = |name: InteriorCutRead| {
        move |(lo, hi): (f64, f64)| decide(name, Margin::<T>::between(lo, hi), band)
    };
    let half = extent(InteriorCutRead::LoopHalf);
    for &piece in along_h {
        if half(piece)? != Sign::Positive {
            return Ok(Err(LoopTubeRefusal::OffHalf));
        }
    }
    let side = extent(InteriorCutRead::LoopSide);
    let crosses = asked_bare(InteriorCutRead::LoopCrosses, || {
        Ok(some_piece_wholly(along_k, Sign::Positive, side)?
            && some_piece_wholly(along_k, Sign::Negative, side)?)
    })?;
    Ok(if crosses {
        Ok(())
    } else {
        Err(LoopTubeRefusal::NoCrossing)
    })
}

/// **A height on the half-meridian against a loop's tube**, by the
/// extents of its pieces along the axis (`heights`,
/// [`geom_brep::SsiLaneOf::extents_along`]), from the point `height` is
/// read from: `Negative` below the whole tube, `Positive` above it,
/// `Zero` within its heights.
///
/// # Errors
///
/// An end read in band.
pub(super) fn height_against_tube<T: Decide>(
    heights: &[(f64, f64)],
    height: T,
    band: Band,
) -> Result<Sign, Undecided> {
    common_side(heights, |end| {
        decide(
            InteriorCutRead::LoopHeight,
            Margin::of(height).less(end),
            band,
        )
    })
}

/// **Whether an edge stands clear of a cut's half-meridian**, by the
/// region it can occupy (`cover`, [`crate::cover::edge_cover_linked`]): the
/// half-meridian lies in the plane through `center` normal to `k`, on the
/// side `h` of it points to, so an edge wholly on one side of that plane, or
/// wholly on the far side of the axis, does not meet it.
///
/// It is one question ([`InteriorCutRead::EdgeClear`]): which of the three
/// readings shows it is on no record, and nothing goes on from it.
///
/// # Errors
///
/// The first reading left in band, where none shows it.
pub(super) fn clear_of_meridian<T: Decide>(
    cover: &geom::cover::Cover<T>,
    (center, h, k): (Point3<T>, Vec3<T>, Vec3<T>),
    band: Band,
) -> Result<bool, Undecided> {
    use geom_core::ladder::{Answering, Rung, climb};
    let (low, high) = cover.range_along(center, k);
    let (_, toward) = cover.range_along(center, h);
    let readings = [
        (low, Sign::Positive),
        (high, Sign::Negative),
        (toward, Sign::Negative),
    ];
    let end = |end: T| decide(InteriorCutRead::EdgeEnd, Margin::of(end), band);
    asked_bare(InteriorCutRead::EdgeClear, || {
        // any-climb: pin — a_region_in_band_of_the_plane_is_clear_by_the_half
        climb(Answering::Any, readings, |(at, side)| match end(at) {
            Ok(read) if read == side => Rung::Answers(()),
            Ok(_) => Rung::Passes,
            Err(diag) => Rung::InBand(diag),
        })
        .into_reading()
        .map(|clear| clear.is_some())
    })
}

/// **Whether some piece of a tube lies wholly on `side`**, its extent read
/// by `read`: a search over the pieces through the ladder
/// ([`geom_core::ladder::climb`]), a piece that `read` does not decide
/// kept, and refused only where no piece answers. Whichever piece answers,
/// the answer is one ([`geom_core::ladder::Answering::Any`]): a piece across
/// the plane says nothing of a crossing that another shows.
///
/// # Errors
///
/// The kept reading, where no piece answers and one was undecided.
fn some_piece_wholly(
    pieces: &[(f64, f64)],
    side: Sign,
    read: impl Fn((f64, f64)) -> Result<Sign, Undecided>,
) -> Result<bool, Undecided> {
    use geom_core::ladder::{Answering, Rung, climb};
    let piece = |&extent: &(f64, f64)| match read(extent) {
        Ok(s) if s == side => Rung::Answers(()),
        Ok(_) => Rung::Passes,
        Err(diag) => Rung::InBand(diag),
    };
    // any-climb: pin — a_whole_loop_that_places_a_cut_in_leaves_no_escalation
    climb(Answering::Any, pieces, piece)
        .into_reading()
        .map(|answer| answer.is_some())
}

#[cfg(test)]
mod clear_edge_rows {
    #![allow(clippy::unwrap_used)]
    use super::clear_of_meridian;
    use geom_core::{Band, Point3, Tol, Vec3};

    /// Whether the segment from `a` to `b` is clear of the half-meridian about
    /// `y` on `x`'s side.
    fn clear(a: [f64; 3], b: [f64; 3]) -> bool {
        let at = |[x, y, z]: [f64; 3]| Point3::new(x, y, z);
        let cover = geom::cover::Cover::segment(at(a), at(b)).unwrap();
        let frame = (Point3::origin(), Vec3::unit_x(), Vec3::unit_z());
        clear_of_meridian(&cover, frame, Band::linear(Tol::witness()).unwrap()) == Ok(true)
    }

    /// **An edge is clear of a cut's half-meridian on one side of its plane, or
    /// past the axis**, and not where it only misses it between its ends or
    /// stands in band of it.
    #[test]
    fn an_edge_is_clear_beside_the_plane_or_past_the_axis() {
        assert!(clear([0.5, 0.0, 0.1], [0.7, 0.3, 0.4]), "one side");
        assert!(clear([0.5, 0.0, -0.1], [-0.7, 0.3, -0.4]), "the other");
        assert!(clear([-0.5, 0.0, -0.1], [-0.7, 0.3, 0.4]), "past the axis");
        assert!(!clear([0.5, 0.0, -0.1], [0.7, 0.3, 0.4]), "across it");
        assert!(!clear([0.5, 0.0, 0.0], [0.7, 0.3, 0.4]), "touching it");
    }

    /// **A region in band of the meridian's plane is clear by the half it lies
    /// on.** *Breaks if* the search stops at its first undecided reading.
    #[test]
    fn a_region_in_band_of_the_plane_is_clear_by_the_half() {
        let band = Band::linear(Tol::witness()).unwrap();
        let hair = (band.zero() * band.escalate()).sqrt();
        assert!(clear([-0.5, 0.0, hair], [-0.7, 0.3, 0.4]));
        assert!(!clear([0.5, 0.0, hair], [0.7, 0.3, 0.4]));
    }
}

#[cfg(test)]
mod loop_tube_rows {
    #![allow(clippy::unwrap_used)]
    use super::{LoopTubeRefusal, height_against_tube, read_loop_tube};
    use geom_brep::SsiLaneOf as _;
    use geom_core::{Band, Point3, Sign, Tol, Vec3};

    /// A tube by its pieces' corners.
    type Tube = [([f64; 3], [f64; 3])];

    /// The pieces' extents along `by` from the origin.
    fn extents(tube: &Tube, by: Vec3<f64>) -> Vec<(f64, f64)> {
        geom_brep::SsiLane::marched().extents_along((Point3::origin(), by), tube)
    }

    /// The reading of the cut on the half-meridian through `+x` of the
    /// sphere about the origin poled on `z`: the half-plane `x > 0`, the
    /// meridian plane `y = 0`; `None` where it is undecided.
    fn read(tube: &Tube) -> Option<Result<(), LoopTubeRefusal>> {
        let band = Band::linear(Tol::witness()).unwrap();
        let (h, k) = (Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 1.0, 0.0));
        read_loop_tube::<f64>(&extents(tube, h), &extents(tube, k), band).ok()
    }

    /// `height` along `z` against `tube`.
    fn place(tube: &Tube, height: f64) -> Sign {
        let band = Band::linear(Tol::witness()).unwrap();
        height_against_tube(&extents(tube, Vec3::new(0.0, 0.0, 1.0)), height, band).unwrap()
    }

    /// **A height in band of a tube piece's end is no final refusal**: over
    /// a box the end is a position, which a smaller box may move either way,
    /// so a height 5 nm over it may be decided there. Red where the end is
    /// read as a bound that only shrinks.
    #[test]
    fn a_height_in_band_of_a_tubes_end_is_not_final() {
        use geom_core::{Interval, Real as _};
        let band = Band::new(1e-9, 1e-8).unwrap();
        let got = height_against_tube(&[(-1.0, 0.0)], Interval::from_f64(5e-9), band);
        let why = got.unwrap_err().erased();
        assert!(why.in_band() && !why.terminal_sliver, "{why:?}");
    }

    /// **An extent's two ends are its box's least and greatest corners**
    /// to rounding, in random frames.
    #[test]
    fn an_extent_is_its_boxs_eight_corners() {
        let mut g = test_utils::fuzz::start("an_extent_is_its_boxs_eight_corners");
        for _ in 0..test_utils::fuzz::scaled(4000) {
            let p = |g: &mut test_utils::fuzz::Rng, r: f64| {
                [g.range(-r, r), g.range(-r, r), g.range(-r, r)]
            };
            let (c, d, lo) = (p(&mut g, 5.0), p(&mut g, 1.0), p(&mut g, 5.0));
            let w = g.log_uniform(1e-12, 1.0);
            let hi = lo.map(|x| x + w * g.unit());
            let along = Vec3::new(d[0], d[1], d[2]);
            let centre = Point3::new(c[0], c[1], c[2]);
            let got = geom_brep::SsiLane::marched().extents_along((centre, along), &[(lo, hi)])[0];
            let corners: [f64; 8] = core::array::from_fn(|corner| {
                let pick = |i: usize| if (corner >> i) & 1 == 0 { lo[i] } else { hi[i] };
                along.dot(Point3::new(pick(0), pick(1), pick(2)) - centre)
            });
            let least = corners.into_iter().fold(f64::INFINITY, f64::min);
            let most = corners.into_iter().fold(f64::NEG_INFINITY, f64::max);
            let slack = 1e-13;
            assert!(
                (got.0 - least).abs() <= slack && (got.1 - most).abs() <= slack,
                "{got:?} against [{least:e}, {most:e}]"
            );
        }
    }

    /// **A tube that places a cut-in leaves no escalation on the record**,
    /// from whichever piece it is walked. A loop that crosses the
    /// meridian's plane has a piece across it, which is wholly on neither
    /// side, and the pieces on each side answer past it.
    #[test]
    fn a_whole_loop_that_places_a_cut_in_leaves_no_escalation() {
        // A loop of 12 boxes about the circle round (0.8, 0) of radius
        // 0.3 at height 0.5, each box holding its arc.
        let at = |k: usize| {
            let a = core::f64::consts::TAU * (k as f64 + 0.5) / 12.0;
            (0.8 + 0.3 * a.cos(), 0.3 * a.sin())
        };
        let loop_: Vec<([f64; 3], [f64; 3])> = (0..12)
            .map(|k| {
                let ((x0, y0), (x1, y1)) = (at(k), at(k + 1));
                (
                    [x0.min(x1) - 0.02, y0.min(y1) - 0.02, 0.4],
                    [x0.max(x1) + 0.02, y0.max(y1) + 0.02, 0.6],
                )
            })
            .collect();
        let mut left = Vec::new();
        for start in 0..12 {
            let mut tube = loop_.clone();
            tube.rotate_left(start);
            let (got, run) = geom_core::k_stats::detached(|| read(&tube));
            assert_eq!(got, Some(Ok(())), "from piece {start}");
            let r = run.recorded();
            println!(
                "from {start}: {} verdicts, {} escalations",
                r.verdicts.len(),
                r.escalations.len()
            );
            if !r.escalations.is_empty() {
                left.push((start, r.escalations.len()));
            }
        }
        assert!(left.is_empty(), "placed, with escalations: {left:?}");
    }

    /// **Each of the loop's three readings refuses the tube it should**:
    /// a piece off the cut's half-plane, no piece wholly on one side of
    /// the meridian's plane, and a boundary hit within the tube's heights.
    /// A piece that straddles a plane is a box about the loop, and leaves
    /// the reading undecided. A tube that passes the first two places hits
    /// below and above it.
    #[test]
    fn each_loop_tube_reading_refuses_its_own_tube() {
        let below = ([0.4, -0.1, 0.1], [0.6, -0.02, 0.3]);
        let above = ([0.4, 0.02, 0.1], [0.6, 0.1, 0.3]);
        let crosses = [below, above];
        assert_eq!(
            read(&crosses),
            Some(Ok(())),
            "a tube in the half-plane, across the plane"
        );
        assert_eq!(
            read(&[below, ([-0.6, 0.02, 0.1], [-0.1, 0.1, 0.3])]),
            Some(Err(LoopTubeRefusal::OffHalf)),
            "a piece past the axis's plane"
        );
        assert_eq!(
            read(&[below, ([-0.1, 0.02, 0.1], [0.6, 0.1, 0.3])]),
            None,
            "a piece across the axis's plane"
        );
        assert_eq!(
            read(&[above, ([0.4, 0.2, 0.1], [0.6, 0.3, 0.3])]),
            Some(Err(LoopTubeRefusal::NoCrossing)),
            "every piece on the positive side"
        );
        assert_eq!(
            read(&[below, ([0.4, -0.3, 0.1], [0.6, -0.2, 0.3])]),
            Some(Err(LoopTubeRefusal::NoCrossing)),
            "every piece on the negative side"
        );
        assert_eq!(
            read(&[above, ([0.4, -0.1, 0.1], [0.6, 0.1, 0.3])]),
            None,
            "a piece straddling the plane is shown on neither side"
        );
        assert_eq!(place(&crosses, 0.0), Sign::Negative, "a hit below the tube");
        assert_eq!(place(&crosses, 0.5), Sign::Positive, "a hit above the tube");
        assert_eq!(
            place(&crosses, 0.2),
            Sign::Zero,
            "a hit within the tube's heights"
        );
    }
}

#[cfg(test)]
#[path = "loop_crosses_question_rows.rs"]
mod loop_crosses_question_rows;
