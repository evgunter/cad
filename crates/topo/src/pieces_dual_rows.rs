//! **A dual reads the roles its base reads**
//! ([`crate::props::AtRestPolicy::roles_at_base`]): a shell no aimed ray
//! reads takes its role off the sign of its volume, which a dual's lane
//! does not certify, so the dual reads it at its base on the body copied
//! out, before any round of it at the dual; where the base refuses the
//! copy, the role refuses with the copy's reason. Each row is a dual's
//! build, sort or role read held against the same at its base.
//!
//! Red with the dual's base reading gone (the trait's default `None`):
//! the needle stays under the brick's solid, the split's two needles stay
//! one solid, the union with a needle refuses, the ellipse-trimmed wall
//! refuses at the dual's own round 0, and the copy-refused bodies sort
//! or refuse otherwise than with the copy's reason.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Decide, Dual64, Tol};

use crate::FinishedBody as _;
use crate::body::Body;
use crate::copy_out::CopyOutError;
use crate::pieces::{PieceSortError, sort_into_pieces};
use crate::props::{AtRestPolicy, MassPropsError, ShellClassifyError};
use crate::test_support_fixtures::{assert_copies_alike, brick, pieces};

type Range = (f64, f64);

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> Band {
    Band::linear(tol()).unwrap()
}

fn needle_width() -> f64 {
    crate::test_support_fixtures::needle_width(tol())
}

/// Every brick of `boxes` filed under one solid, then `extra`.
fn one_solid<T: Decide + AtRestPolicy>(boxes: &[[Range; 3]], extra: Option<Body<T>>) -> Body<T> {
    let mut body = Body::<T>::new();
    for &[x, y, z] in boxes {
        crate::graft_disjoint_all_keyed(&mut body, &brick::<T>(x, y, z, tol())).unwrap();
    }
    if let Some(extra) = extra {
        crate::graft_disjoint_all_keyed(&mut body, &extra).unwrap();
    }
    body.merge_all_solids().unwrap();
    body
}

fn sort<T: Decide + AtRestPolicy>(body: &mut Body<T>) -> Result<(), PieceSortError> {
    sort_into_pieces(body, band(), tol(), T::quad_lane(), None)
}

/// Whether `body`, its shells filed under one solid, holds a shell that
/// only its base reads: no aimed ray reads it, and the dual's own walk of
/// its volume ([`crate::props::own_role_walk_set`]) decides no role. At
/// an ε where none does, the row stands down loudly: its answers agree
/// without the base's reading (at ε 1e-6 the dual's own sums decide a
/// needle [`needle_width`] across).
fn base_reads_a_shell<T: Decide + AtRestPolicy>(body: &Body<T>) {
    use crate::props::{Budget, FaceWalk, SignCertificate, own_role_walk_set};
    use crate::side_reader::{SideUnread, side_at_infinity};
    use crate::solid_contain::{SolidContainment, SolidFaces};
    let mut merged = body.clone();
    merged.merge_all_solids().unwrap();
    let base_only = |shell| {
        let no_ray = matches!(
            side_at_infinity(
                &merged,
                &SolidFaces::of_shell(&merged, shell),
                band(),
                || { Err::<SolidContainment, ()>(()) }
            ),
            Ok(Err(SideUnread::Fallback { .. }))
        );
        let faces = &merged.get_shell(shell).unwrap().faces;
        let own_decides = SignCertificate::at_round_zero(
            &merged,
            faces,
            band(),
            tol(),
            None,
            FaceWalk::Mapped,
            Budget::KERNEL,
        )
        .is_ok_and(|mut c| {
            own_role_walk_set(&mut [&mut c], crate::validate::PLUS_V_SIGN)
                .pop()
                .is_some_and(|r| r.is_ok())
        });
        no_ray && !own_decides
    };
    if !merged.shells().any(|(shell, _)| base_only(shell)) {
        test_utils::vacuity::stood_down(
            "every shell's rays or the dual's own sums read its role at this ε",
            "the row is a witness only where a role is its base's alone",
        );
    }
}

/// **A needle beside a brick is a piece of its own at a dual too**, the
/// needle's role read at the base, and the dual's sort files it under a
/// solid of its own exactly as `f64`'s does.
#[test]
fn a_needle_beside_a_brick_sorts_at_a_dual_as_at_f64() {
    let w = needle_width();
    let boxes = [
        [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)],
        [(3.0, 4.0), (0.0, w), (0.0, w)],
    ];
    let mut plain = one_solid::<f64>(&boxes, None);
    let mut dual = one_solid::<Dual64>(&boxes, None);
    base_reads_a_shell(&dual);
    sort(&mut plain).expect("f64 reads every role");
    sort(&mut dual).expect("the dual reads every role at its base");
    assert_eq!(pieces(&plain).len(), 2, "f64: the needle is a piece");
    assert_eq!(pieces(&dual), pieces(&plain), "the dual's pieces are f64's");
}

/// A U, `brick ∖ notch`, whose two prongs are a needle's width thick,
/// split by the plane that width below its top: the side above is two
/// needles, each a piece of its own. `None` where the U or the split
/// refuses.
fn needles_above_a_split<T: Decide + geom_core::Bounds + AtRestPolicy>() -> Option<Body<T>> {
    let w = needle_width();
    let rest = |b: Body<T>| crate::finish(crate::Built::of(b), tol()).unwrap();
    let block = rest(brick::<T>((0.0, 3.0), (0.0, 1.0), (0.0, 1.0), tol()));
    let notch = rest(brick::<T>((w, 3.0 - w), (-1.0, 2.0), (0.5, 2.0), tol()));
    let u = match crate::subtract(&block, &notch, tol()).ok()? {
        crate::BooleanResult::Body(r) => r.body,
        crate::BooleanResult::Empty => return None,
    };
    let plane = crate::test_support::split_plane(
        geom_core::Point3::new(0.0, 0.0, 1.0 - w).map(T::from_f64),
        geom_core::Vec3::new(0.0, 0.0, 1.0).map(T::from_f64),
        tol(),
    );
    match crate::split(&u, &plane, tol()).ok()?.above {
        crate::SplitPart::Body(b) => Some(b.into_body()),
        crate::SplitPart::Empty => None,
    }
}

/// **A split leaving two needles holds the plain build's pieces at a
/// dual**, and its body copied out to `f64` stores what the plain
/// build's copy stores, solids and shells included.
#[test]
fn a_split_leaving_two_needles_copies_out_to_the_plain_builds_pieces() {
    let Some(plain) = needles_above_a_split::<f64>() else {
        test_utils::vacuity::stood_down(
            "the U or its split refuses at this ε",
            "the row reads the split's pieces",
        );
        return;
    };
    let dual = needles_above_a_split::<Dual64>().expect("the dual builds what f64 builds");
    base_reads_a_shell(&dual);
    assert_eq!(pieces(&plain).len(), 2, "f64: two needles, two pieces");
    assert_eq!(pieces(&dual), pieces(&plain), "the dual's pieces are f64's");
    assert_copies_alike("the split's needles", &dual, &plain, tol());
}

/// `far brick ∪ needle`, both at rest: two pieces, the needle's side read
/// off its volume by the boolean's point-in-solid walk.
fn far_brick_and_needle<T: Decide + geom_core::Bounds + AtRestPolicy>() -> Body<T> {
    let w = needle_width();
    let rest = |b: Body<T>| crate::finish(crate::Built::of(b), tol()).unwrap();
    let far = rest(brick::<T>((3.0, 4.0), (0.0, 1.0), (0.0, 1.0), tol()));
    let needle = rest(brick::<T>((0.0, 1.0), (0.0, w), (0.0, w), tol()));
    match crate::union(&far, &needle, tol()).expect("the union builds") {
        crate::BooleanResult::Body(r) => r.body.into_body(),
        crate::BooleanResult::Empty => panic!("the union is not empty"),
    }
}

/// **A union with a needle builds at a dual as at `f64`**: point
/// containment reads the needle's side at the base, so the union holds
/// two pieces, and the dual body copied out stores what the plain
/// build's copy stores.
#[test]
fn a_union_with_a_needle_builds_at_a_dual_as_at_f64() {
    let plain = far_brick_and_needle::<f64>();
    let dual = far_brick_and_needle::<Dual64>();
    base_reads_a_shell(&dual);
    assert_eq!(pieces(&plain).len(), 2, "f64: two pieces");
    assert_eq!(pieces(&dual), pieces(&plain), "the dual's pieces are f64's");
    assert_copies_alike("the union", &dual, &plain, tol());
}

/// **A needle beside a brick, and a union with a needle, at
/// `Dual<Interval>` as at `Interval`**: the dual's pieces are its base's
/// at the enclosure scalar too.
#[test]
fn a_needle_sorts_and_unions_at_dual_interval_as_at_interval() {
    use geom_core::{DualInterval, Interval};
    let w = needle_width();
    let boxes = [
        [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)],
        [(3.0, 4.0), (0.0, w), (0.0, w)],
    ];
    let mut plain = one_solid::<Interval>(&boxes, None);
    let mut dual = one_solid::<DualInterval>(&boxes, None);
    base_reads_a_shell(&dual);
    sort(&mut plain).expect("Interval reads every role");
    sort(&mut dual).expect("the dual reads every role at its base");
    assert_eq!(pieces(&plain).len(), 2, "Interval: the needle is a piece");
    assert_eq!(pieces(&dual), pieces(&plain), "the dual's pieces");
    let plain = far_brick_and_needle::<Interval>();
    let dual = far_brick_and_needle::<DualInterval>();
    assert_eq!(pieces(&plain).len(), 2, "Interval: two pieces");
    assert_eq!(pieces(&dual), pieces(&plain), "the dual's union");
}

/// **A face the dual's own round 0 refuses is read at the base**: the
/// ellipse-trimmed cylinder wall's curved face has no closed form, so a
/// dual's round 0 refuses it (`NotIsoRectangle`), and the base reads it
/// through its quadrature lane. The dual's volume role is `f64`'s through
/// its lane, refusal and all (the face carries no pcurve cache, which the
/// lane needs). Red with the dual's base reading gone or the base read
/// with no lane (`NotIsoRectangle`), and with a base refusal read as a
/// role.
#[test]
fn a_face_the_duals_round_zero_refuses_is_read_at_the_base() {
    for phi in [0.2, 0.4, 0.8] {
        let (plain, face, _) = crate::test_support_fixtures::oblique_rim_wall_in::<f64>(phi);
        let (dual, _, _) = crate::test_support_fixtures::oblique_rim_wall_in::<Dual64>(phi);
        let shell = plain.get_face(face).unwrap().shell;
        let theirs =
            crate::props::shell_volume_role(&plain, shell, band(), tol(), f64::quad_lane());
        let ours = crate::props::shell_volume_role(&dual, shell, band(), tol(), None);
        assert_eq!(ours, theirs, "φ {phi}: the dual's volume role is f64's");
        assert!(
            matches!(
                ours,
                Err(ShellClassifyError::Props {
                    source: MassPropsError::Face {
                        source: geom_brep::props::PropsError::QuadratureUnsupported { .. },
                        ..
                    },
                    ..
                })
            ),
            "φ {phi}: read through the quadrature: {ours:?}"
        );
    }
}

/// A pending cube: every surface pending, so no face of it offers an aim,
/// its volume refuses at `f64`, and no edge on it certifies at the base,
/// so its body does not copy out.
fn pending_cube<T: Decide + AtRestPolicy>() -> Body<T> {
    let mut pending = brick::<T>((6.0, 7.0), (0.0, 1.0), (0.0, 1.0), tol());
    for surface in pending.surfaces.values_mut() {
        *surface = crate::SurfaceSlot::Pending;
    }
    pending
}

/// Whether `e` is `shell`'s role refused on a copy an edge stopped, the
/// rays' corner, where one was set aside, beside it.
fn refused_on_the_copy(shell: crate::ShellKey, e: &ShellClassifyError) -> bool {
    match e {
        ShellClassifyError::Corner {
            shell: s, volume, ..
        } => *s == shell && refused_on_the_copy(shell, volume),
        ShellClassifyError::Props {
            shell: s,
            source: MassPropsError::BaseUncopied { source },
        } => *s == shell && matches!(**source, CopyOutError::Edge { .. }),
        _ => false,
    }
}

/// **At a dual no copy is no role, and no sort**: a needle beside a
/// brick under one solid, and a pending cube as a solid of its own.
/// `f64` reads the needle `Outer` and sorts three solids; the dual cannot
/// copy the body out, so the needle's role, which only its base reads,
/// refuses with the copy's reason, and so does the sort, though one
/// decided `Outer` stands beside it. Red with the sort's refusal of a
/// copy-refused role gone (it moves nothing and answers `Ok`), and with a
/// refused copy read as `Outer`.
#[test]
fn a_role_refuses_with_the_copys_reason_where_the_base_refuses_the_copy() {
    fn body<T: Decide + AtRestPolicy>() -> Body<T> {
        let w = needle_width();
        let mut body = one_solid::<T>(
            &[
                [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)],
                [(3.0, 4.0), (0.0, w), (0.0, w)],
            ],
            None,
        );
        crate::graft_disjoint_all_keyed(&mut body, &pending_cube()).unwrap();
        body
    }
    let mut plain = body::<f64>();
    let mut dual = body::<Dual64>();
    let needle = plain.shells().nth(1).unwrap().0;
    assert_eq!(
        crate::props::shell_role(&plain, needle, band(), tol(), f64::quad_lane()),
        Ok(crate::ShellRole::Outer),
        "f64 reads the needle"
    );
    let ours = crate::props::shell_role(&dual, needle, band(), tol(), None);
    assert!(
        ours.as_ref().is_err_and(|e| refused_on_the_copy(needle, e)),
        "the dual refuses the needle on its copy: {ours:?}"
    );
    sort(&mut plain).expect("f64 reads every role it needs");
    assert_eq!(pieces(&plain).len(), 3, "f64: three solids");
    match sort(&mut dual) {
        Err(PieceSortError::RoleUnread { shell, source }) if shell == needle => {
            assert!(refused_on_the_copy(needle, &source), "{source:?}");
        }
        other => panic!("the dual's sort refuses with the copy's reason: {other:?}"),
    }
    assert_eq!(pieces(&dual).len(), 2, "nothing moved at the dual");
}

/// **A shell `f64` cannot read refuses at a dual with the copy's
/// reason**: a pending cube filed beside two cubes under one solid
/// refuses `RoleUnread` at both scalars, at `f64` on its pending face and
/// at the dual on the copy that face stops, and nothing moves.
#[test]
fn a_shell_f64_cannot_read_refuses_at_a_dual_with_the_copys_reason() {
    let cubes = [
        [(0.0, 1.0), (0.0, 1.0), (0.0, 1.0)],
        [(3.0, 4.0), (0.0, 1.0), (0.0, 1.0)],
    ];
    let mut plain = one_solid::<f64>(&cubes, Some(pending_cube()));
    let mut dual = one_solid::<Dual64>(&cubes, Some(pending_cube()));
    let third = plain.shells().nth(2).unwrap().0;
    match sort(&mut plain) {
        Err(PieceSortError::RoleUnread {
            shell,
            source:
                ShellClassifyError::Props {
                    source: MassPropsError::PendingFace { .. },
                    ..
                },
        }) if shell == third => {}
        other => panic!("f64 refuses the pending shell on its face: {other:?}"),
    }
    match sort(&mut dual) {
        Err(PieceSortError::RoleUnread { shell, source }) if shell == third => {
            assert!(refused_on_the_copy(third, &source), "{source:?}");
        }
        other => panic!("the dual refuses the pending shell on its copy: {other:?}"),
    }
    assert_eq!(dual.solids().count(), 1, "nothing moved at the dual");
}

/// A brick and an inside-out needle, each a solid of its own.
fn a_brick_and_an_inside_out_needle<T: Decide + AtRestPolicy>() -> Body<T> {
    let w = needle_width();
    let mut body = brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol());
    let needle = brick::<T>((3.0, 4.0), (0.0, w), (0.0, w), tol())
        .revert()
        .expect("the needle reverts");
    crate::graft_disjoint_all_keyed(&mut body, &needle).unwrap();
    body
}

/// **A set's roles come back in its members' order at a dual**: check 7
/// walks every solid as one set, and at a dual the inside-out needle is
/// the solid refused, as at `f64`, never the brick beside it. Red with
/// the base's roles handed back in another order than the members (the
/// brick is refused), at every ε.
#[test]
fn a_set_of_solids_reads_each_its_own_role_at_a_dual() {
    let plain = a_brick_and_an_inside_out_needle::<f64>();
    let dual = a_brick_and_an_inside_out_needle::<Dual64>();
    let needle = plain.solids().nth(1).unwrap().0;
    let at_f64 = crate::validate::validate_geometric_structural(&plain, tol());
    assert_eq!(
        at_f64,
        Err(vec![crate::ValidationError::NegativeVolume {
            solid: needle
        }]),
        "f64 refuses the inside-out needle alone"
    );
    assert_eq!(
        crate::validate::validate_geometric_structural(&dual, tol()),
        at_f64,
        "the dual's check 7 is f64's, solid for solid"
    );
}

/// **Members on two bodies refuse at a dual, before any copy or walk**:
/// the base reading copies one body out, so a set spanning two is
/// refused whole (`MassPropsError::Corrupt`) rather than read on the
/// first member's copy. The second body's face keys are not the first's,
/// so a walk of them on the first body's copy would reach faces it does
/// not hold. Red with the identity check gone or made after the walk.
#[test]
fn members_on_two_bodies_refuse_at_a_dual() {
    use crate::props::{Budget, FaceWalk, RoleWalkRefusal, SignCertificate, role_walk_set};
    let a = brick::<Dual64>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol());
    let b = crate::test_support_fixtures::brick_with_fresh_keys::<Dual64>(
        (3.0, 4.0),
        (0.0, 1.0),
        (0.0, 1.0),
        tol(),
    );
    assert!(
        b.faces().all(|(k, _)| a.get_face(k).is_none()),
        "the second body's face keys are not the first's"
    );
    let round_zero = |body| {
        let faces: Vec<crate::FaceKey> = Body::faces(body).map(|(k, _)| k).collect();
        SignCertificate::at_round_zero(
            body,
            &faces,
            band(),
            tol(),
            None,
            FaceWalk::Mapped,
            Budget::KERNEL,
        )
        .expect("a brick's faces read at round 0")
    };
    let (mut on_a, mut on_b) = (round_zero(&a), round_zero(&b));
    let roles = role_walk_set(&mut [&mut on_a, &mut on_b], crate::validate::PLUS_V_SIGN);
    assert_eq!(roles.len(), 2);
    for role in roles {
        assert!(
            matches!(
                role,
                Err(RoleWalkRefusal::Refused(MassPropsError::Corrupt { .. }))
            ),
            "{role:?}"
        );
    }
}

/// A needle a solid of its own, beside a pending cube a solid of its own:
/// the needle's side is its base's alone, and the body does not copy out.
fn a_needle_beside_a_pending_cube() -> Body<Dual64> {
    let w = needle_width();
    let mut body = brick::<Dual64>((0.0, 1.0), (0.0, w), (0.0, w), tol());
    crate::graft_disjoint_all_keyed(&mut body, &pending_cube()).unwrap();
    body
}

/// **A refused copy reads as the copy's own refusal, one reading**: the
/// validator's reading of `BaseUncopied` is the base door's reading of
/// the record it refused (here an edge on a pending surface), not a
/// defect of its own. Red with every refused copy read as a defect.
#[test]
fn a_refused_copy_reads_as_the_refusal_of_its_record() {
    let body = a_needle_beside_a_pending_cube();
    let Err(source) = crate::copy_out::copied_out(&body, tol()) else {
        panic!("the pending cube's body does not copy out")
    };
    let CopyOutError::Edge { error, .. } = &source else {
        panic!("an edge on a pending surface refuses the copy: {source:?}")
    };
    let read = crate::validate::classify_mass_props(&MassPropsError::BaseUncopied {
        source: Box::new(source.clone()),
    });
    let (why, recourse, _) = crate::validate::classify_certify(error);
    assert_eq!(read.why, why, "the edge door's reason");
    assert_eq!(read.recourse, recourse, "the edge door's recourse");
    assert_ne!(
        read.recourse,
        geom_core::KERNEL_OR_FILE_DEFECT_ENDING,
        "a pending surface is a placeholder, not a defect"
    );
}

/// A needle a solid of its own, beside a cube a solid of its own whose
/// every plane's origin is NaN: the needle's side is its base's alone,
/// and the base refuses the body's copy on an edge of a NaN plane.
fn a_needle_beside_a_nan_cube() -> Body<Dual64> {
    let w = needle_width();
    let nan = <Dual64 as geom_core::Real>::from_f64(f64::NAN);
    let mut body = brick::<Dual64>((0.0, 1.0), (0.0, w), (0.0, w), tol());
    let mut poisoned = brick::<Dual64>((6.0, 7.0), (0.0, 1.0), (0.0, 1.0), tol());
    for surface in poisoned.surfaces.values_mut() {
        if let crate::SurfaceSlot::Described(geom::Surface::Plane { frame, .. }) = surface {
            *frame = frame.with_origin(geom_core::Point3::new(nan, nan, nan));
        }
    }
    crate::graft_disjoint_all_keyed(&mut body, &poisoned).unwrap();
    body
}

/// **Point containment at a dual refuses a refused copy as such**: a
/// point off a needle whose side only its base reads, on a body the base
/// will not copy (an edge on a NaN plane), refuses `BaseUncopied` with
/// the copy's reason, never `VolumeUncertified` (whose words say the
/// solid is fine). A pending face, the copy's other common stop, reads as
/// `PendingFace`, naming the pending face, though it is a face of the
/// other solid: the copy is of the whole body, so a dual refuses the
/// needle for it where `f64`'s walk, which reads only the needle's faces,
/// answers. Red with the refused copy flattened into `VolumeUncertified`.
#[test]
fn point_containment_at_a_dual_refuses_a_refused_copy_as_such() {
    use crate::solid_contain::PointInSolidError;
    let far = geom_core::Point3::new(0.5, 5.0, 5.0).map(<Dual64 as geom_core::Real>::from_f64);
    let body = a_needle_beside_a_nan_cube();
    let needle = body.solids().next().unwrap().0;
    let read = crate::solid_contain::point_in_solid_of(&body, needle, far, band(), tol());
    assert!(
        matches!(
            &read,
            Err(PointInSolidError::BaseUncopied { source, .. })
                if matches!(**source, CopyOutError::Edge { .. })
        ),
        "{read:?}"
    );
    let body = a_needle_beside_a_pending_cube();
    let needle = body.solids().next().unwrap().0;
    let read = crate::solid_contain::point_in_solid_of(&body, needle, far, band(), tol());
    assert!(
        matches!(read, Err(PointInSolidError::PendingFace { .. })),
        "{read:?}"
    );
}

/// **A refused copy has one standing at point containment and at the
/// validator**: for every arm of the copy's refusal, each nested refusal
/// of its own roster, `PointInSolidError::BaseUncopied`'s `refusal()`
/// and the validator's reading of it (`classify_point_in_solid`, through
/// `classify_mass_props`) agree. Red with either standing read apart from
/// the copy's own (an `ApproxUnfitted` the ladder aborts on, which the
/// validator reads as a limit).
#[test]
fn a_refused_copy_stands_alike_at_both_readers() {
    use crate::solid_contain::PointInSolidError;
    let samples = crate::test_support_samples::copy_out_errors();
    let mut arms: Vec<String> = samples
        .iter()
        .map(|e| {
            format!("{e:?}")
                .chars()
                .take_while(|c| c.is_alphanumeric())
                .collect()
        })
        .collect();
    arms.sort();
    arms.dedup();
    assert_eq!(arms.len(), 8, "every arm of the copy's refusal: {arms:?}");
    for source in samples {
        let e = PointInSolidError::BaseUncopied {
            face: crate::FaceKey::default(),
            source: Box::new(source.clone()),
        };
        let (_, _, theirs) = crate::validate::classify_point_in_solid(&e);
        assert_eq!(e.refusal(), theirs, "{source:?}");
    }
}

/// **`reads_roles_at_base` answers as `roles_at_base` does, at every
/// scalar**: the reader checks a set's bodies before it asks the base,
/// on the first's word that the base will be asked. Red with either
/// answered by hand apart from the other.
#[test]
fn a_scalar_reads_at_its_base_exactly_where_its_base_answers() {
    fn agree<T: Decide + AtRestPolicy>(what: &str) {
        let body = brick::<T>((0.0, 1.0), (0.0, 1.0), (0.0, 1.0), tol());
        let faces: Vec<crate::FaceKey> = body.faces().map(|(k, _)| k).collect();
        let answers = T::roles_at_base(
            crate::lane_seal::Token(()),
            &body,
            &[&faces],
            band(),
            tol(),
            crate::validate::PLUS_V_SIGN,
        )
        .is_some();
        assert_eq!(
            T::reads_roles_at_base(crate::lane_seal::Token(())),
            answers,
            "{what}"
        );
    }
    agree::<f64>("f64");
    #[cfg(feature = "probe")]
    agree::<geom_core::Probe>("the probe");
    agree::<geom_core::Interval>("Interval");
    agree::<geom_core::Sym<f64>>("Sym<f64>");
    agree::<Dual64>("Dual64");
    agree::<geom_core::DualInterval>("Dual<Interval>");
}

/// **A refused copy refuses the whole query at point containment**: it
/// is about the body, the same at every point and every ray, so it is
/// none of sideless, in band or confined, and a ray walk takes it as
/// fatal (`as_ray_fault`) rather than setting the ray aside. Red with
/// `BaseUncopied` ranked sideless.
#[test]
fn a_refused_copy_is_fatal_to_a_ray_walk() {
    use crate::solid_contain::PointInSolidError;
    for source in crate::test_support_samples::copy_out_errors() {
        let e = PointInSolidError::BaseUncopied {
            face: crate::FaceKey::default(),
            source: Box::new(source),
        };
        assert!(
            !e.sideless() && !e.in_band() && !e.confined() && !e.inconclusive(),
            "{e:?}"
        );
    }
}
