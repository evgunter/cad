//! **The at-rest rows**: a rim arc the whole reading carried, certified
//! again as an `Intersection` edge of its spline wall and its curved
//! partner. The edge certificate holds the carrier the reading fitted,
//! and refuses it once either surface stands off it by more than the
//! band. Each row names the mutant that turns it red, and runs at the
//! run's ε.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::{Curve3, NurbsSurface, Surface};
use geom_core::spline::KnotVector;
use geom_core::test_support::fixture_lever;
use geom_core::{Point3, Vec3};

use super::carry_rows::{ball, band, listed, pt, wall};
use crate::WallImageStop;
use crate::certify::{CertCheck, CertifyError, EdgeCurve, EdgeCurveSpec, NurbsLane};
use crate::description::{CurveSelector, EdgeDescriptionSpec, SurfacePair};
use crate::edge_nurbs::{PXN_FIT_SAMPLES, PlaneNurbsRefusal, curved_nurbs_limbs};
use crate::keys::SurfaceKey;
use crate::pair_section::{CarriedComponent, SsiLane};
use crate::ssi::certify::SectionLimbRead;
use crate::ssi::{PointLever, SsiLimb, SsiTube};

/// The cylinder along `x` about `(y, z) = (1.15·s, 1.6·s)` of radius
/// `0.5·s`: it cuts [`wall`] in one arc from side to side, its upper
/// crossing past the wall's top.
fn rod(s: f64) -> Surface<f64> {
    Surface::Cylinder {
        frame: geom::Frame::new(pt(0.0, 1.15 * s, 1.6 * s), Vec3::unit_x(), Vec3::unit_z()),
        radius: geom::Radius::fixture(0.5 * s, geom_core::Tol::witness()),
    }
}

/// The ring torus about the vertical axis through `(0, 4.15·s, 1.6·s)`,
/// of radii `3·s` and `0.5·s`: beside [`wall`] its tube runs along `x` as
/// [`rod`] does, bending away from the wall toward its sides.
fn ring(s: f64) -> Surface<f64> {
    Surface::Torus {
        frame: geom::Frame::new(pt(0.0, 4.15 * s, 1.6 * s), Vec3::unit_z(), Vec3::unit_x()),
        ring: geom::RingTorus::fixture(3.0 * s, 0.5 * s, geom_core::Tol::witness()),
    }
}

/// The cone about the line of [`rod`]'s axis, its apex `3·s` off [`wall`]'s
/// middle along `x` and its section there `0.5·s` in radius: it cuts the
/// wall as the rod does, its arc rising toward the wide side.
fn horn(s: f64) -> Surface<f64> {
    Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(
            pt(-3.0 * s, 1.15 * s, 1.6 * s),
            Vec3::unit_x(),
            Vec3::unit_z(),
        ),
        geom::ConeSlope::fixture(0.5f64 / 3.0),
    ))
}

fn chart(wall: &Surface<f64>) -> &NurbsSurface<f64> {
    let Surface::Nurbs(net) = wall else {
        unreachable!("the fixture's wall is a spline")
    };
    net
}

/// The edge certificate of `carrier` over `span` as the `Intersection` of
/// `partner` and `wall`, its witness the carrier's own middle.
pub(super) fn at_rest(
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
    partner: &Surface<f64>,
    wall: &Surface<f64>,
    extent: f64,
) -> Result<EdgeCurve<f64>, CertifyError> {
    let witness = carrier.mid_point(t0, t1);
    witnessed(carrier, (t0, t1), witness, partner, wall, extent).0
}

/// [`at_rest`] under the witness `witness`, with the partner's key.
fn witnessed(
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
    witness: Point3<f64>,
    partner: &Surface<f64>,
    wall: &Surface<f64>,
    extent: f64,
) -> (Result<EdgeCurve<f64>, CertifyError>, SurfaceKey) {
    let mut arena = slotmap::SlotMap::<SurfaceKey, Surface<f64>>::with_key();
    let (k1, k2) = (arena.insert(partner.clone()), arena.insert(wall.clone()));
    let edge = EdgeCurve::certify(
        EdgeCurveSpec {
            description: EdgeDescriptionSpec::Intersection {
                pair: SurfacePair::new(k1, k2),
                selector: CurveSelector::Witness(witness),
            },
            carrier: crate::StatedCurve::new(carrier.clone()),
            param_start: t0,
            param_end: t1,
        },
        carrier.eval(t0),
        carrier.eval(t1),
        move |k| arena.get(k).cloned().ok_or(crate::SurfaceMiss::Stale),
        crate::ReachBounds::exact(fixture_lever(extent)),
        band(),
        NurbsLane::certified(),
    );
    (edge, k1)
}

/// **A carried rim arc certifies at rest against its partner, and refuses
/// once either surface stands off it**: a sphere at `s = 0.01, 1, 10, 100`, a
/// cylinder, a torus and a cone at `s = 1`, each against the lofted wall. The
/// carrier the whole reading fitted certifies as the pair's
/// `Intersection` edge, its tube proved on the wall's chart. With the
/// partner's radius a thousand ε larger, a cone's nappe pushed as far
/// out along its normal, the arc lies on the wall and off
/// the partner, and with the wall pushed out as far it lies on the
/// partner and off the wall: the certificate refuses the first on the
/// on-locus residual, which the arc as fitted passes on both surfaces,
/// and the second as an arc the wall has no image of, with the wall's
/// distance. With either
/// moved a thousandth of ε the cylinder's certificate reads as it does
/// unmoved, and its witness is held to the carrier's middle and to the
/// partner. A sphere's reports the least sine of its radius against the
/// wall's normal over the interior feet.
///
/// Where the arc bends in the chart the wall's image of it follows the
/// bend: it is built on the arc's own knots, as the trace built the one
/// it certified, so a sphere's and the torus's arcs hold at every row as
/// the cylinder's, straight in the chart, does.
///
/// Red against: a resolver with no arm for the pair
/// (`CertifyError::Unimplemented`); the wall's image built on a uniform
/// chain of eight spans with no knot taken where it misses
/// (`carrier_image::UNBROKEN_ROUNDS` 0), which misses the arc's bend in the
/// chart; limbs 1 and 2 read against one surface
/// alone, which leaves an arc a thousand ε off the other to the tube.
#[test]
fn a_carried_rim_arc_certifies_at_rest_and_refuses_once_a_surface_stands_off_it() {
    let eps = band().zero();
    let cases = [
        ("the sphere", 1e-2, ball(1e-2, (0.0, 1.1, 0.0), 0.4)),
        ("the sphere", 1.0, ball(1.0, (0.0, 1.1, 0.0), 0.4)),
        ("the sphere", 10.0, ball(10.0, (0.0, 1.1, 0.0), 0.4)),
        ("the sphere", 100.0, ball(100.0, (0.0, 1.1, 0.0), 0.4)),
        ("the cylinder", 1.0, rod(1.0)),
        ("the torus", 1.0, ring(1.0)),
        ("the cone", 1.0, horn(1.0)),
    ];
    for (what, s, partner) in &cases {
        let w = wall(*s);
        let comp = first(&listed(&w, partner));
        let extent = 2.0 * s;
        // The carrier as the reading fitted it, against a partner whose
        // radius is `dr` larger and a wall pushed out by `dy`.
        let against = |dr: f64, dy: f64| {
            let wall = Surface::Nurbs(std::sync::Arc::new(
                chart(&w).map_points(|p| p + Vec3::new(0.0, dy, 0.0)),
            ));
            at_rest(
                &comp.carrier,
                comp.span,
                &swollen(partner, dr),
                &wall,
                extent,
            )
        };
        let straight = matches!(partner, Surface::Cylinder { .. });
        let near = [
            ("as fitted", (0.0, 0.0)),
            ("the partner a thousandth of ε off", (1e-3 * eps, 0.0)),
            ("the wall a thousandth of ε off", (0.0, 1e-3 * eps)),
        ];
        // The cylinder's certificate is the cheap one: it reads all three.
        for (moved, (dr, dy)) in near.into_iter().take(if straight { 3 } else { 1 }) {
            let read = against(dr, dy);
            assert!(
                read.is_ok(),
                "s = {s}, {what}, {moved}: the arc certifies at rest: {:?}",
                read.err()
            );
        }
        for (moved, (dr, dy)) in [
            ("the partner a thousand ε off", (1e3 * eps, 0.0)),
            ("the wall a thousand ε off", (0.0, 1e3 * eps)),
        ] {
            let read = against(dr, dy);
            // Off the partner the arc's image stands and limb 1 refuses
            // it; off the wall there is no image, and the refusal is the
            // image's own, with the wall's distance.
            let off_the_wall = matches!(
                read,
                Err(CertifyError::PlaneNurbs(PlaneNurbsRefusal::WallImage(
                    WallImageStop::OffWall { distance, .. }
                ))) if dy != 0.0 && distance >= band().escalate() && distance <= dy
            );
            assert!(
                off_the_wall
                    || off_a_surface(&read)
                    || matches!(
                        read,
                        Err(CertifyError::PlaneNurbs(PlaneNurbsRefusal::Limb {
                            limb: SsiLimb::OnLocus,
                            ..
                        })) if dy == 0.0
                    ),
                "s = {s}, {what}, {moved}: the arc refuses as off its locus: {read:?}"
            );
        }
        if let Surface::Cylinder { frame, .. } = *partner {
            let axis = frame.axis();
            // A witness is pinned to the carrier's middle and to the
            // partner: the middle slid along the cylinder's rulings stays
            // on the partner and leaves the middle; the wall's point
            // beside the middle, off the arc, leaves the partner.
            let (t0, t1) = comp.span;
            let mid = comp.carrier.mid_point(t0, t1);
            let (slid, _) = witnessed(
                &comp.carrier,
                comp.span,
                mid + axis * (1e3 * eps),
                partner,
                &w,
                extent,
            );
            assert!(
                matches!(
                    slid,
                    Err(CertifyError::ResidualExceeded {
                        check: CertCheck::WitnessMidpoint,
                        ..
                    })
                ),
                "s = {s}, {what}: a witness a thousand ε along the arc's partner is not the \
                 carrier's middle: {slid:?}"
            );
            let foot = chart(&w)
                .project(mid)
                .best
                .expect("the middle's run holds an iterate");
            let beside = chart(&w).eval(foot.u, foot.v + 1e-3);
            let (off, key) = witnessed(&comp.carrier, comp.span, beside, partner, &w, extent);
            assert!(
                matches!(
                    off,
                    Err(CertifyError::ResidualExceeded {
                        check: CertCheck::WitnessSurfaceResidual { surface },
                        ..
                    }) if surface == key
                ),
                "s = {s}, {what}: a witness on the wall beside the arc is off the partner, \
                 named by its key: {off:?}"
            );
        }
        let Surface::Sphere { frame, .. } = partner else {
            continue;
        };
        let center = frame.origin();
        let limbs = curved_nurbs_limbs(
            &comp.carrier,
            comp.span,
            partner,
            chart(&w),
            fixture_lever(extent),
            band(),
        )
        .unwrap_or_else(|e| panic!("s = {s}, {what}: the lane's limbs hold: {e:?}"));
        assert!(
            matches!(limbs.tube, SsiTube::Chart { .. }),
            "s = {s}, {what}: the tube is proved on the wall's chart: {:?}",
            limbs.tube
        );
        let sine = least_sine(&comp.carrier, comp.span, center, chart(&w));
        assert!(
            (limbs.min_sin_theta - sine).abs() <= 1e-9,
            "s = {s}, {what}: the least sine the lane reports, {}, is the sphere's radius \
             against the wall's normal at the interior feet, {sine}",
            limbs.min_sin_theta
        );
    }
}

/// The section's first carried component.
fn first(section: &crate::pair_section::PairSection<f64>) -> CarriedComponent<f64> {
    section
        .carry(Some(SsiLane::marched()), band())
        .expect("the section carries")
        .components()
        .first()
        .expect("the section holds an arc")
        .clone()
}

/// `partner` with its radius, a torus's minor one, `dr` larger; a cone
/// with its opening nappe `dr` farther out along its normal.
fn swollen(partner: &Surface<f64>, dr: f64) -> Surface<f64> {
    match partner.clone() {
        Surface::Sphere {
            frame: carrier_frame,
            radius,
        } => Surface::Sphere {
            frame: carrier_frame,
            radius: geom::Radius::fixture(radius.get() + dr, geom_core::Tol::witness()),
        },
        Surface::Cylinder {
            frame: carrier_frame,
            radius,
        } => Surface::Cylinder {
            frame: carrier_frame,
            radius: geom::Radius::fixture(radius.get() + dr, geom_core::Tol::witness()),
        },
        Surface::Torus {
            frame: carrier_frame,
            ring,
        } => {
            let major_radius = ring.major_radius();
            let minor_radius = ring.minor_radius();
            Surface::Torus {
                frame: carrier_frame,
                ring: geom::RingTorus::fixture(
                    major_radius,
                    minor_radius + dr,
                    geom_core::Tol::witness(),
                ),
            }
        }
        Surface::Cone(cone) => {
            let frame = cone.held_frame();
            let slope = cone.slope();
            Surface::Cone(geom::Cone::at_apex(
                geom::Frame::new(
                    cone.apex() - frame.axis() * (dr / slope.sin()),
                    frame.axis(),
                    frame.u_ref(),
                ),
                slope,
            ))
        }
        other => panic!("the rows' partners are curved: {:?}", other.kind()),
    }
}

/// The least sine, over the lane's interior feet, of the angle between
/// the sphere's radius through a foot and the wall's normal there, each
/// foot the wall's nearest point to the carrier's.
fn least_sine(
    carrier: &Curve3<f64>,
    (t0, t1): (f64, f64),
    center: Point3<f64>,
    wall: &NurbsSurface<f64>,
) -> f64 {
    let last = PXN_FIT_SAMPLES - 1;
    (1..last)
        .map(|i| {
            let p = carrier.eval(t0 + (t1 - t0) * f64::from(i) / f64::from(last));
            let foot = wall.project(p).best.expect("the run holds an iterate");
            let jet = wall.ders(foot.u, foot.v);
            let (n, r) = (jet.du.cross(jet.dv), jet.point - center);
            r.cross(n).norm() / (r.norm() * n.norm())
        })
        .fold(f64::INFINITY, f64::min)
}

/// The flat wall `y = 1` over `x ∈ [−1, 1]`, `z ∈ [0, 2]`, bilinear.
fn flat() -> NurbsSurface<f64> {
    let k = || KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = [-1.0, 1.0]
        .into_iter()
        .flat_map(|x| [0.0, 2.0].map(|z| pt(x, 1.0, z)))
        .collect();
    NurbsSurface::new(k(), k(), control, vec![1.0; 4]).unwrap()
}

/// **A sphere touching the wall has no `Intersection` edge there, read
/// at its own radius**: the sphere of radius `0.1` resting on the flat
/// wall at `(0, 1, 1)`, and a line of length ε on the wall through the
/// touch. At the first interior sample the sphere's radius and the wall's
/// normal are parallel to within the band over the sphere's curvature
/// radius, the shorter of it and the unit extent.
///
/// Red against: an arm read on the wall's curvature alone, which is flat
/// here and names the extent.
#[test]
fn a_sphere_touching_the_wall_is_not_transverse_at_its_curvature_radius() {
    let half = 0.5 * band().zero();
    let touch = Surface::Sphere {
        frame: geom::Frame::new(pt(0.0, 1.1, 1.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(0.1, geom_core::Tol::witness()),
    };
    let line = Curve3::line(pt(0.0, 1.0, 1.0), geom_core::UnitVec3::exact_x());
    let refused = curved_nurbs_limbs(
        &line,
        (-half, half),
        &touch,
        &flat(),
        fixture_lever(1.0),
        band(),
    )
    .expect_err("a tangent contact is no crossing");
    assert!(
        matches!(
            refused,
            PlaneNurbsRefusal::NotTransverse {
                sample: 1,
                lever: PointLever::CurvatureRadius,
                ..
            }
        ),
        "the first interior sample refuses on the sphere's curvature radius: {refused:?}"
    );
}

/// **A sample's arm reads the wall's curvature where the wall is the
/// tighter surface**: a sphere of radius `100` resting on the lofted
/// wall's crest (`(0, 1.15, 1)`, where the wall's curvature across its
/// rulings is `0.3`), a line of length ε along the crest's ruling, the
/// extent `10`. The wall's curvature radius (`3.3`) is the shortest of
/// the three lengths; the sphere's (`100`) is longer than the extent.
///
/// Red against: an arm read on the partner's curvature alone, which
/// names the extent.
#[test]
fn a_flat_sphere_touching_a_curved_wall_is_not_transverse_at_the_walls_curvature_radius() {
    let half = 0.5 * band().zero();
    let w = wall(1.0);
    let touch = Surface::Sphere {
        frame: geom::Frame::new(pt(0.0, 101.15, 1.0), Vec3::unit_z(), Vec3::unit_x()),
        radius: geom::Radius::fixture(100.0, geom_core::Tol::witness()),
    };
    let line = Curve3::line(pt(0.0, 1.15, 1.0), geom_core::UnitVec3::exact_x());
    let refused = curved_nurbs_limbs(
        &line,
        (-half, half),
        &touch,
        chart(&w),
        fixture_lever(10.0),
        band(),
    )
    .expect_err("a tangent contact is no crossing");
    assert!(
        matches!(
            refused,
            PlaneNurbsRefusal::NotTransverse {
                sample: 1,
                lever: PointLever::CurvatureRadius,
                ..
            }
        ),
        "the first interior sample refuses on the wall's curvature radius: {refused:?}"
    );
}

/// What the certificate reads of an arc one of whose surfaces stands off
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum StandOff {
    /// Within the band's zero: the arc certifies.
    Certifies,
    /// Between the band's zero and its escalation bound: undecided on
    /// the on-locus residual.
    Escalates,
    /// Past the escalation bound: off the locus, definitely.
    Refuses,
    /// Past the escalation bound on a moved wall: definitely off where
    /// limb 1's best iterate reads as a foot, and otherwise undecided on
    /// the iterate's straddle, the enclosure from zero to its distance
    /// ([`stopped_short`]).
    PastTheBand,
}

/// Whether `read` ends as the arc shown off one surface of its pair
/// (CURVE's PR 11579: the strongest thing either surface shows).
fn off_a_surface(read: &Result<EdgeCurve<f64>, CertifyError>) -> bool {
    matches!(
        read,
        Err(CertifyError::Incidence(r)) if matches!(r.read(), crate::IncidenceRead::Off(Some(_)))
    )
}

/// Whether `read` refuses undecided on limb 1's straddle of a best
/// iterate that is no foot: an escalation of the on-locus residual whose margin, at
/// `f64`, is an enclosure, which only the straddle mints there.
fn stopped_short(read: &Result<EdgeCurve<f64>, CertifyError>) -> bool {
    matches!(
        read,
        Err(CertifyError::Escalated {
            check: CertCheck::PlaneNurbsOnLocus,
            cause,
            ..
        }) if cause.margin.kind() == geom_core::MarginKind::Enclosure
    )
}

impl StandOff {
    fn holds(self, read: &Result<EdgeCurve<f64>, CertifyError>) -> bool {
        match self {
            Self::Certifies => read.is_ok(),
            // Since CURVE's PR 11579 a refusal is judged by both surfaces of
            // its pair, and a read that shows the arc in the band of one
            // outranks the limb's escalation, which proves nothing.
            Self::Escalates => {
                matches!(
                    read,
                    Err(CertifyError::Escalated {
                        check: CertCheck::PlaneNurbsOnLocus,
                        ..
                    })
                ) || matches!(read, Err(CertifyError::Incidence(r)) if r.shown_in_band())
            }
            // Off the partner limb 1 refuses the image; off the wall
            // there is no image to refuse. Since PR 11579 a read that shows
            // the arc off either surface ends it as off that surface.
            Self::Refuses => {
                matches!(
                    read,
                    Err(CertifyError::PlaneNurbs(
                        PlaneNurbsRefusal::Limb {
                            limb: SsiLimb::OnLocus,
                            ..
                        } | PlaneNurbsRefusal::WallImage(WallImageStop::OffWall { .. })
                    ))
                ) || off_a_surface(read)
            }
            Self::PastTheBand => Self::Refuses.holds(read) || stopped_short(read),
        }
    }
}

/// **The band the stand-off is decided on is the run's**: a carried arc
/// against a partner swollen, or a wall pushed out, by a multiple of ε
/// certifies up to ε, escalates on the on-locus residual from there to
/// ten ε, and refuses on it past that: definitely, or on a moved wall
/// undecided where limb 1's best iterate is no foot ([`StandOff::PastTheBand`],
/// DESIGN `[tolerance.recourse]` (iv)). The cylinder's arc is
/// read at seven multiples either side of both bounds; the sphere's at
/// `s = 0.01`, whose certificates are the dearer,
/// at the three nearest them. The wall is pushed along `y`, which is
/// `0.96` of its normal at the sphere's arc, so the multiples stand that
/// far inside their intervals.
///
/// Red against: the lane's limbs decided on a band half as wide, or 1.5,
/// 2 or 10 times wider.
#[test]
fn the_stand_off_is_decided_on_the_runs_band() {
    use StandOff::{Certifies, Escalates, PastTheBand, Refuses};
    let eps = band().zero();
    let whole = [
        (0.5, Certifies),
        (0.75, Certifies),
        (1.25, Escalates),
        (1.5, Escalates),
        (8.0, Escalates),
        (12.0, Refuses),
        (20.0, Refuses),
    ];
    let nearest = [(0.75, Certifies), (1.25, Escalates), (12.0, Refuses)];
    let cases = [
        ("the cylinder", 1.0, rod(1.0), &whole[..]),
        (
            "the sphere",
            1e-2,
            ball(1e-2, (0.0, 1.1, 0.0), 0.4),
            &nearest[..],
        ),
    ];
    for (what, s, partner, ladder) in &cases {
        let w = wall(*s);
        let comp = first(&listed(&w, partner));
        let against = |dr: f64, dy: f64| {
            let wall = Surface::Nurbs(std::sync::Arc::new(
                chart(&w).map_points(|p| p + Vec3::new(0.0, dy, 0.0)),
            ));
            at_rest(
                &comp.carrier,
                comp.span,
                &swollen(partner, dr),
                &wall,
                2.0 * s,
            )
        };
        for (moved, (dr, dy)) in [("the partner", (1.0, 0.0)), ("the wall", (0.0, 1.0))] {
            for &(k, expected) in *ladder {
                let expected = match expected {
                    Refuses if dy > 0.0 => PastTheBand,
                    other => other,
                };
                let read = against(k * eps * dr, k * eps * dy);
                // The sphere's arc with the wall 0.75 ε off it, at
                // ε = 1e-12: the arc's foot path lands on the wall's side
                // short of each end and runs along it. The image breaks
                // at the landing and holds the path, and limb 3 does not
                // link its tube along the side
                // (`work/sectarms/a-rim-arc-standing-off-its-wall-misses-its-own-corner-at-1e-12.md`).
                let corner = eps <= test_utils::least_eps()
                    && *s < 1.0
                    && k < 1.0
                    && dy != 0.0
                    && matches!(
                        read,
                        Err(CertifyError::PlaneNurbs(PlaneNurbsRefusal::TubeNotOneArc {
                            cause: crate::ssi::OneArcRefusal::Unlinked,
                            ..
                        }))
                    );
                assert!(
                    expected.holds(&read) || corner,
                    "{what}, {moved} {k} ε off: {expected:?} expected, read {read:?}"
                );
            }
        }
    }
}

/// **An arc that leaves the wall past its rim between two of the image's
/// nodes is refused**: the flat wall `y = 1` over `z ∈ [0, 2]`, and a
/// sphere whose section circle of radius `0.3` on the wall's plane dips
/// `d` below the rim `z = 0`, its lowest point half a node past the
/// hundredth of 256 spans. The carrier is `d` off the wall there while
/// it stays on the wall's plane, which the wall's polynomial extension
/// past the rim is. The carrier's image is held to the wall's knot
/// rectangle by the image function (its feet are the wall's, and a
/// control point the interpolation puts past a side is put on it), so
/// limb 2 reads the wall itself under the dip and the carrier's own
/// distance from it:
///
/// - a dip in the band (3 ε) escalates at limb 2's value on the chart,
///   its margin the dip to within 20 %;
/// - a dip past the band refuses as the carrier off the wall: the foot
///   path leaves the band where the arc leaves the rim, and the refusal
///   is the image's, with the wall's distance there, at every ε.
///
/// An arc a micrometre inside the rim certifies. Limb 2's own hold of an
/// image to the rectangle (`chart_domain_limb`) is the row below's, for
/// an image this function did not make.
///
/// Red against: neither the image nor limb 2 held to the rectangle (the
/// dip then reaches limb 3, whose boxes are cut to the rectangle, and
/// refuses `TubeNotOneArc` there).
#[test]
fn an_arc_that_dips_past_the_walls_rim_between_two_nodes_is_refused_at_limb_2() {
    let eps = band().zero();
    let rho = 0.3_f64;
    let wall = Surface::Nurbs(std::sync::Arc::new(flat()));
    // The lowest point at fraction 100.5/256 of a span of one radian.
    let at = 100.5 / 256.0;
    let dipping = |d: f64| {
        let centre_z = rho - d;
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(pt(0.0, 1.1, centre_z), Vec3::unit_z(), Vec3::unit_x()),
            radius: geom::Radius::fixture((rho * rho + 0.01).sqrt(), geom_core::Tol::witness()),
        };
        let carrier = Curve3::Circle(geom::Circle::new(
            geom::Frame::new(pt(0.0, 1.0, centre_z), Vec3::unit_y(), -Vec3::unit_z()),
            geom_core::Size::fixture(rho),
        ));
        at_rest(&carrier, (-at, 1.0 - at), &sphere, &wall, 1.0)
    };
    let inside = dipping(-1e-6);
    assert!(
        inside.is_ok(),
        "an arc whose lowest point is a micrometre inside the rim certifies: {:?}",
        inside.err()
    );
    // In the band: limb 2's value on the chart escalates, on the dip.
    let read = dipping(3.0 * eps);
    match &read {
        Err(CertifyError::Escalated { cause, .. })
            if cause.predicate == SectionLimbRead::HullValueChart.erased() =>
        {
            let margin = cause
                .margin
                .diagnostic_f64_for_error_text()
                .value()
                .expect("an f64 read is a point margin");
            assert!(
                (margin / (3.0 * eps) - 1.0).abs() <= 0.2,
                "the escalated margin {margin:e} is the dip {:e}",
                3.0 * eps
            );
        }
        other => panic!(
            "an arc dipping 3 ε past the rim escalates at limb 2's value on the chart: {other:?}"
        ),
    }
    // Past the band: the wall has no image of the arc. Its path leaves
    // the band where the arc leaves the wall, and the refusal is the
    // image's, with the wall's distance where the path stopped, at
    // every ε.
    for k in [30.0, 100.0, 400.0] {
        let d = k * eps;
        let read = dipping(d);
        let Err(CertifyError::PlaneNurbs(PlaneNurbsRefusal::WallImage(WallImageStop::OffWall {
            distance: off,
            ..
        }))) = read
        else {
            panic!("an arc dipping {k} ε = {d:e} m past the rim is off the wall: {read:?}");
        };
        assert!(
            off >= band().escalate() && off <= d,
            "an arc dipping {k} ε = {d:e} m: the foot past the band stands {off:e} m off the \
             arc, past the band and no farther than the dip"
        );
    }
}

/// **A general row whose image leaves the wall's knot rectangle between
/// two nodes is not certified**: the dipping arc of the row above,
/// certified alone through `PcurveCache::admit_fit` as an edge
/// that owes no limb 3 would be, on two images.
///
/// - **An image that follows the arc out**: the cubic through the arc's
///   own chart points on the wall's plane, the dip between a few of its
///   nodes, as a stored row may hold. Past the rim the composite
///   reads the wall's polynomial extension, on which the carrier still
///   lies, so the hull bound alone holds the carrier `d` off the wall.
///   Check 4 holds the image to the rectangle (`chart_domain_limb`): a
///   dip of `ε/2` certifies with its reach in the envelope, and a deeper
///   one refuses or is undecided, past the band from `30ε` up: the reach is
///   a bound, which shows no point of the image off the rectangle.
/// - **The mint's own image** (`FittedLane::general_image`), which its
///   producer holds to the rectangle: the same verdicts, read as the
///   carrier's distance from the wall under the dip, or, where the foot
///   path's corner at the rim is not resolved at the cap or the dip is
///   past the band, as the producer's refusal of the image.
///
/// An arc a micrometre inside the rim certifies on either.
///
/// Red against: a check 4 that does not hold the image to the knot
/// rectangle (every dip of the followed image certifies, up to `1e-5` m
/// at ε = 1e-9), and one that reads the control hull alone (the arc
/// inside the rim refuses: its lowest control `v` is past the rim).
#[test]
fn a_general_row_whose_image_leaves_the_knot_rectangle_is_not_certified() {
    use crate::pcurve_cache::PcurveCertifyError as E;
    let eps = band().zero();
    let rho = 0.3_f64;
    let wall = Surface::Nurbs(std::sync::Arc::new(flat()));
    let at = 100.5 / 256.0;
    let span = (-at, 1.0 - at);
    let arc = |d: f64| {
        Curve3::Circle(geom::Circle::new(
            geom::Frame::new(pt(0.0, 1.0, rho - d), Vec3::unit_y(), -Vec3::unit_z()),
            geom_core::Size::fixture(rho),
        ))
    };
    let lane = crate::FittedLane::<f64>::certified();
    let certify = |carrier: &Curve3<f64>, image: geom::NurbsCurve2<f64>| {
        crate::PcurveCache::admit_fit(image, span.0, span.1, carrier, &wall, band(), lane)
    };
    // The arc's own chart points on the wall's plane: `u = (x + 1)/2`,
    // `v = z/2`, past the rim where the arc is.
    let followed = |d: f64| {
        let carrier = arc(d);
        // Nodes close enough that the cubic holds the arc within the
        // band, and far enough apart that the widest dip lies between a
        // few of them.
        let nodes: u32 = if eps >= 1e-7 {
            16
        } else if eps >= 1e-10 {
            256
        } else {
            1024
        };
        let params: Vec<f64> = (0..=nodes)
            .map(|i| f64::from(i) / f64::from(nodes))
            .collect();
        let points: Vec<geom_core::Point2<f64>> = params
            .iter()
            .map(|s| {
                let p = carrier.eval(span.0 + s);
                geom_core::Point2::new(0.5 * (p.x + 1.0), 0.5 * p.z)
            })
            .collect();
        let image = geom::NurbsCurve2::interpolate_with_params(&points, 3, &params)
            .expect("the arc's chart points interpolate")
            .on_domain(span.0, span.1)
            .expect("the image is put on the arc's interval");
        certify(&carrier, image)
    };
    let minted = |d: f64| {
        let carrier = arc(d);
        lane.general_image(&carrier, span, &wall, band())
    };
    // The followed image's deepest dip is 30 ε: check 4 cuts every piece
    // past the rim in half sixteen times, and a wider dip is more of them.
    type Row<'a> = &'a dyn Fn(f64) -> Result<crate::PcurveCache<f64>, E>;
    let rows: [(&str, Row<'_>, &[f64]); 2] = [
        ("an image that follows the arc out", &followed, &[3.0, 30.0]),
        ("the mint's image", &minted, &[3.0, 30.0, 400.0]),
    ];
    for (what, row, dips) in rows {
        let inside =
            row(-1e-6).unwrap_or_else(|e| panic!("{what}: an arc inside the rim certifies: {e:?}"));
        let half = row(0.5 * eps)
            .unwrap_or_else(|e| panic!("{what}: a dip of half the band certifies: {e:?}"));
        assert!(
            half.certificate().envelope >= 0.5 * eps,
            "{what}: a dip of half the band is in the envelope: {:?} against {:?}",
            half.certificate(),
            inside.certificate()
        );
        for &k in dips {
            let d = k * eps;
            let read = row(d);
            let refused = matches!(
                read,
                Err(E::FittedLimb { .. }
                    | E::FittedCertificate { .. }
                    | E::Incidence(..)
                    | E::WallImage(WallImageStop::OffWall { .. }))
            );
            let undecided = match &read {
                Err(
                    E::FittedEscalated { cause, .. }
                    | E::Escalated {
                        check: crate::pcurve_cache::PcurveCheck::GeneralLane,
                        cause,
                        ..
                    },
                ) => k < 10.0 || cause.edge_reach().above,
                _ => false,
            };
            assert!(
                refused || undecided,
                "{what}: a row whose arc dips {k} ε = {d:e} m past the rim is not certified: \
                 {read:?}"
            );
        }
    }
}

/// **The curved lane's door takes no plane**: a plane has its own lane,
/// so the curved one refuses it as the wrong one.
///
/// Red against: a door that admits any analytic partner.
#[test]
fn the_curved_lane_takes_no_plane() {
    let plane = Surface::Plane {
        frame: geom::Frame::new(pt(0.0, 0.0, 1.0), Vec3::unit_z(), Vec3::unit_x()),
    };
    let line = Curve3::line(pt(0.0, 1.0, 1.0), geom_core::UnitVec3::exact_x());
    let refused = curved_nurbs_limbs(
        &line,
        (-0.5, 0.5),
        &plane,
        &flat(),
        fixture_lever(1.0),
        band(),
    );
    assert!(
        matches!(refused, Err(PlaneNurbsRefusal::WrongLane { .. })),
        "a plane is not the curved lane's partner: {refused:?}"
    );
}

/// How a rim pose is held: the pair and the rim turned together about
/// `(1, 2, 3)`, and the partner's stored frame alone spun, a sphere's
/// about `(1, 2, 3)` through its centre and a cylinder's about its axis.
#[derive(Clone, Copy, Debug)]
struct Held {
    turned: f64,
    spun: f64,
}

/// Whether a quarter of a rim `s` times 0.225 across certifies at rest
/// between a sphere at latitude `rise` (a cylinder at 0) and a wall
/// resting on the rim, its far row off the partner's tangent there by
/// `lean` of a fifth of the wall's height at the rim's start, middle and
/// end.
fn rim_rests(s: f64, rise: f64, lean: [f64; 3], held: Held) -> bool {
    let tol = geom_core::Tol::witness();
    let about = Vec3::new(1.0, 2.0, 3.0).normalize();
    let origin = pt(0.0, 0.0, 0.0);
    let turn = geom_core::Affine3::rotation_about_axis(origin, about, held.turned);
    let axis = if rise == 0.0 { Vec3::unit_z() } else { about };
    let spin = geom_core::Affine3::rotation_about_axis(origin, axis, held.spun).linear;
    let (r, tall, unit) = (0.225 * s, 0.3 * s, 0.06 * s);
    let (sin, cos) = rise.sin_cos();
    let frame = |z: f64| {
        geom::Frame::new(
            turn.transform_point(pt(0.0, 0.0, z)),
            turn.linear * (spin * Vec3::unit_z()),
            turn.linear * (spin * Vec3::unit_x()),
        )
    };
    let partner = if rise == 0.0 {
        Surface::Cylinder {
            frame: frame(0.0),
            radius: geom::Radius::fixture(r, tol),
        }
    } else {
        Surface::Sphere {
            frame: frame(-r * sin / cos),
            radius: geom::Radius::fixture(r / cos, tol),
        }
    };
    let k2 = KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    let k1 = KnotVector::clamped(vec![0.0, 0.0, 1.0, 1.0], 1).unwrap();
    let control = [(1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
        .into_iter()
        .zip(lean)
        .flat_map(|((x, y), lean)| {
            let far = r - tall * sin + lean * unit * cos;
            let up = tall * cos + lean * unit * sin;
            [pt(r * x, r * y, 0.0), pt(far * x, far * y, up)]
        })
        .map(|p| turn.transform_point(p))
        .collect();
    let h = std::f64::consts::FRAC_1_SQRT_2;
    let wall = NurbsSurface::new(k2, k1, control, vec![1.0, 1.0, h, h, 1.0, 1.0]).unwrap();
    let circle = Curve3::circle(
        turn.transform_point(origin),
        turn.linear * Vec3::unit_z(),
        geom_core::Size::fixture(r),
        turn.linear * Vec3::unit_x(),
    );
    at_rest(
        &circle,
        (0.0, std::f64::consts::FRAC_PI_2),
        &partner,
        &Surface::Nurbs(std::sync::Arc::new(wall)),
        s,
    )
    .is_ok()
}

/// Whether `f64` covers a rim of size `s` whose wall leans by `least` at
/// its shallowest. The rim runs along a side of the wall, and is read as
/// that side's piece where every zero beside it lies within ε of it: within
/// `|φ|`'s bound along the side over the slope across it
/// (`crate::ssi::boundary`'s `side_cover`). The bound is `φ`'s rounding,
/// which grows with `s`. Under this, a pose whose coordinates `f64` holds
/// exactly is covered and the same pose turned is not.
fn covered(s: f64, least: f64) -> bool {
    geom_core::Tol::witness().eps() * least >= 1e-14 * s
}

/// The ways [`rim_rests`] is asked to answer alike in.
const HELD: [Held; 4] = [
    Held {
        turned: 0.0,
        spun: 0.0,
    },
    Held {
        turned: 0.7,
        spun: 0.0,
    },
    Held {
        turned: 0.0,
        spun: 0.7,
    },
    Held {
        turned: 0.7,
        spun: 2.1,
    },
];

/// **A wall leaning off a partner's rim ever less toward an end certifies
/// at rest, however the pair is turned and its partner stored**
/// ([`crate::ssi::enclose::Seat`]): the lean at that end is where the
/// surfaces' angle is least, so a box wide there hides it.
///
/// Red at ε 1e-6 against one frame for the whole wall on the chord
/// between two of its corners, against the world's axes, which hold the
/// upright pose alone, and, at the least lean, against a window read in
/// the frame at its middle alone (`crate::ssi::enclose`'s
/// `along_at_corners`).
#[test]
fn a_rim_leaning_least_at_an_end_certifies_however_it_is_held() {
    for lean in [
        [0.03, 0.5, 1.0],
        [1.0, 0.5, 0.03],
        [0.03, 1.0, 0.03],
        [1e-3, 0.5, 1.0],
    ] {
        if !covered(1.0, f64::min(lean[0], lean[2])) {
            continue;
        }
        for held in HELD {
            let ok = rim_rests(1.0, 0.5, lean, held);
            assert!(ok, "the sphere's rim leaning {lean:?}, {held:?}");
        }
    }
}

/// **The same over the partners, the sizes and the leans**: every pose
/// answers held each way as it does upright, whether that is a certificate
/// or a refusal, and at ε 1e-6 and 1e-9 no fewer certify than the counts
/// below.
///
/// A pose is asked where `f64` covers its rim ([`covered`]).
#[test]
fn a_leaning_rims_answer_does_not_turn() {
    let eps = geom_core::Tol::witness().eps();
    let mut certified = 0;
    for s in [0.01, 1.0, 100.0] {
        for rise in [0.0, 0.1, 0.5, 1.2] {
            for t in [0.3, 0.03, 1e-3] {
                if !covered(s, t) {
                    continue;
                }
                for lean in [[t, 0.5, 1.0], [1.0, 0.5, t], [t, 1.0, t], [t, t, t]] {
                    let answers = HELD.map(|held| rim_rests(s, rise, lean, held));
                    assert!(
                        answers.iter().all(|a| *a == answers[0]),
                        "{s} × the rim at latitude {rise} leaning {lean:?}: {answers:?}"
                    );
                    certified += usize::from(answers[0]);
                }
            }
        }
    }
    let least = match eps {
        1e-6 => 115,
        1e-9 => 136,
        _ => 0,
    };
    assert!(certified >= least, "{certified} of the poses certify");
}
