//! **A pit's apex on the cut is recorded where its side's section face
//! runs on round it.** A unit cylinder about `y`, `0 ≤ y ≤ 1`, with a 30°
//! conical pit sunk from its top, rim radius ½, apex on the axis at
//! `y = 1 − ½ / tan 30°`. A plane through the apex steep enough to miss
//! the pit's wall has material on both sides of it at the apex, and the
//! wall's whole neighbourhood of the apex on one side: the apex is
//! decided ON with one run, mints no null edge, and the side holding the
//! wall holds the apex inside its own section face, a touch the cut made.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{ContactKind, DecisionSite, FinishedBody, RowCell, SplitPart, validate_pseudomanifold};

fn tol() -> Tol {
    Tol::witness()
}

/// The pitted cylinder, and its apex.
fn pit() -> (topo::AtRestBody<f64>, Point3<f64>) {
    let (rim, depth) = (0.5, 0.5 / 30f64.to_radians().tan());
    let floor = 1.0 - depth;
    let profile = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (rim, 1.0), (0.0, floor)]
        .map(|(x, y)| (Point2::new(x, y), 0.0))
        .to_vec();
    let body = revolved_about_y(profile, Revolution::Full, tol());
    (
        finished("the pit", body, tol()),
        Point3::new(0.0, floor, 0.0),
    )
}

/// **The side holding the pit's wall records its apex on its section
/// face.** Planes through the apex, their normals at `γ` from `+y` (0.05,
/// 0.4 and 0.9: the wall above; 2.2: below) and two azimuths. Each split
/// returns one `SplitOn` row, the apex's; the side holding the wall holds
/// one vertex–face record citing it, the apex on that side's section face,
/// and the other side none; both pass tier 3′ against their records, and
/// with the wall's side's records withheld its tier 3′ finds the apex as
/// `UnrecordedContact { VertexOnFace }`.
///
/// Red where the split leaves the touch unrecorded: the wall's side's
/// tier 3′ on its records finds `UnrecordedContact { VertexOnFace }` at
/// the apex.
#[test]
fn a_pits_apex_on_its_sides_section_face_is_recorded() {
    let (body, apex) = pit();
    for gamma in [0.05f64, 0.4, 0.9, 2.2] {
        for psi in [0.0f64, 3.9] {
            let what = format!("the normal at γ {gamma} ψ {psi}");
            let n = Vec3::new(
                gamma.sin() * psi.cos(),
                gamma.cos(),
                -gamma.sin() * psi.sin(),
            );
            let plane = topo::test_support::split_plane(apex, n, tol());
            let cut = topo::split(&body, &plane, tol())
                .unwrap_or_else(|e| panic!("{what}: the split refused: {e:?}"));
            let (wall, other) = if gamma < core::f64::consts::FRAC_PI_2 {
                (&cut.above, &cut.below)
            } else {
                (&cut.below, &cut.above)
            };
            let (SplitPart::Body(wall), SplitPart::Body(other)) = (wall, other) else {
                panic!("{what}: a side is empty");
            };
            for (side, b) in [("the wall's side", wall), ("the other side", other)] {
                assert_eq!(
                    validate_pseudomanifold(b, FinishedBody::records(b), tol()),
                    Ok(()),
                    "{what}: {side}'s tier 3′ on its records"
                );
            }
            let bare = validate_pseudomanifold(wall, &topo::ContactRecords::default(), tol());
            assert!(
                bare.as_ref().is_err_and(|f| f.iter().any(|f| matches!(
                    f,
                    topo::ValidationError::UnrecordedContact {
                        contact: topo::CensusContact::VertexOnFace { .. },
                        ..
                    }
                ))),
                "{what}: the wall's side's tier 3′ with its records withheld finds no \
                 unrecorded vertex on a face: {bare:?}"
            );
            let [row] = cut.coincidences.as_slice() else {
                panic!(
                    "{what}: the split's rows {:?}, not the apex's one",
                    cut.coincidences
                );
            };
            assert!(
                row.site == DecisionSite::SplitOn && row.cells[1] == RowCell::Tool,
                "{what}: the row {row:?}"
            );
            let records = FinishedBody::records(wall);
            let [record] = records.rows() else {
                panic!("{what}: the wall's side records {records:?}, not the apex's one");
            };
            let ContactKind::VertexFace(v, _) = record.kind() else {
                panic!("{what}: the wall's side records {record:?}, not a vertex on a face");
            };
            let at = wall
                .vertex_points()
                .find(|&(k, _)| k == v)
                .map(|(_, p)| p)
                .expect("the recorded vertex is the wall's side's");
            assert!(
                at.distance(apex) <= tol().eps(),
                "{what}: the recorded vertex at {at:?}, not the apex"
            );
            assert_eq!(
                records.decided(),
                vec![0],
                "{what}: the record cites the apex's row"
            );
            assert!(
                FinishedBody::records(other).is_empty(),
                "{what}: the other side records {:?}",
                FinishedBody::records(other)
            );
        }
    }
}
