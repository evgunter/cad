//! **A sliver whose wall closes a lens at one vertex**, read through the
//! verdict door ([`topo::clearance::embedded`]) at both scalars.
//!
//! The seamless drum of radius 0.53 and height 1.1
//! ([`topo::test_support::seamless_drum`]), its one vertex `V` on its top
//! rim, cut by the plane through `V` that holds the rim's tangent there
//! and leans 0.2 rad into the drum: the piece above is a sliver of one
//! vertex, two edges and three faces. The rim circle and the wall's
//! section ellipse are each closed at `V` and tangent there, so the
//! wall's crescent between them is a lens closed at one vertex, each end
//! tied by tier 3 to its own end of the other edge (`injective`'s
//! `closed_lens`). The cap and the section meet at `V` alone, tangent
//! there.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, CertifiedBounds, Point3, Tol, Vec3};
use topo::clearance::{Budgets, CertificateArm, Embedding, EngineRefusal, SharedCell, embedded};
use topo::test_support::lens::{every_pose, sliver};
use topo::{AtRestPolicy, Body, FaceKey, FinishedBody as _};

fn tol() -> Tol {
    Tol::witness()
}

/// The piece of `drum` above the plane through `origin` square to `normal`.
fn above<T: AtRestPolicy>(
    drum: &T::Finished,
    origin: Point3<T>,
    normal: Vec3<T>,
) -> Result<Body<T>, String> {
    let plane = topo::test_support::split_plane(origin, normal, Tol::witness());
    let cut = topo::split(drum, &plane, Tol::witness()).map_err(|e| format!("{e:?}"))?;
    let body = cut.above.body().expect("material above");
    Ok(body.clone().into_body())
}

/// The verdict on `faces` of `body`.
fn verdict<T: AtRestPolicy + CertifiedBounds>(body: &Body<T>, faces: [FaceKey; 2]) -> Embedding {
    let geometric = topo::geometric(body, tol()).expect("tier 3 holds the sliver");
    embedded(
        &geometric,
        faces.to_vec(),
        Band::linear(tol()).unwrap(),
        Budgets {
            max_cell_pairs: 1 << 16,
            ..Budgets::MIN_SEPARATION
        },
    )
    .verdict
}

/// **A sliver whose wall closes a lens at one vertex reads its wall
/// against both its neighbours in every pose**: the crescent against the
/// cap and against the section is embedded, as built, turned, a hundred
/// units out and mirrored at `f64`, and as built and a hundred units out
/// at `Interval`, where the turned and mirrored drums refuse the split
/// itself ([`sliver`]). The cap against the section, tangent at the
/// vertex they share alone, is refused there at once
/// (`work/embedcorner/a-closed-curve-touching-a-face-at-a-vertex-shared-alone-is-read-by-no-corner.md`).
///
/// What it holds is the body's own: that the split builds the sliver of
/// one vertex, two edges and three faces in every pose but the two named,
/// and the door's three verdicts on it. It does not hold the crescent's
/// lens reading, which neither crescent pair needs: in each the other
/// face is read at the vertex and the pair is parted with the crescent
/// unread there. The reading is pinned by `injective`'s
/// `lens_reading_rows`.
///
/// With the at-rest gate in the split, the split refuses the sliver as
/// built, at both scalars: its result is not at rest, the cap against the
/// section refused at their vertex as this row's third verdict is
/// (`work/embedcorner/the-gated-split-of-a-sliver-refuses-on-its-cap-and-section-tangent-at-their-one-vertex.md`).
fn reads_it_in_every_pose<T: AtRestPolicy + CertifiedBounds>(scalar: &str, interval: bool) {
    for p in every_pose::<T>(scalar, tol()) {
        let Some(body) = sliver(&p, interval, above) else {
            continue;
        };
        let (walls, planes): (Vec<FaceKey>, Vec<FaceKey>) = body
            .faces()
            .map(|(f, _)| f)
            .partition(|&f| matches!(body.face_surface(f), Ok(topo::Surface::Cylinder { .. })));
        let (&[wall], &[a, b]) = (walls.as_slice(), planes.as_slice()) else {
            panic!("{}: one wall and two planes", p.what);
        };
        for plane in [a, b] {
            let got = verdict(&body, [wall, plane]);
            assert!(
                matches!(got, Embedding::Embedded),
                "{}: the wall against a plane: {got:?}",
                p.what
            );
        }
        let got = verdict(&body, [a, b]);
        assert!(
            matches!(
                got,
                Embedding::Refused(EngineRefusal::Uncertified {
                    shared: SharedCell::Vertex(_),
                    arm: CertificateArm::Departure,
                    ..
                })
            ),
            "{}: the cap against the section: {got:?}",
            p.what
        );
    }
}

mod at_f64 {
    #[test]
    fn a_sliver_whose_wall_closes_a_lens_at_one_vertex_reads_it_in_every_pose() {
        super::reads_it_in_every_pose::<f64>("f64", false);
    }
}

mod at_interval {
    #[test]
    fn a_sliver_whose_wall_closes_a_lens_at_one_vertex_reads_it_in_every_pose() {
        super::reads_it_in_every_pose::<geom_core::Interval>("Interval", true);
    }
}
