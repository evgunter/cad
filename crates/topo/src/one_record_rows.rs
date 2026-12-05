//! **A token retires each record onto its kept record.**

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;

use crate::body::Body;
use crate::entity::FaceKey;
use crate::test_support_fixtures::prism_z;

fn tol() -> Tol {
    Tol::witness()
}

/// **A run's token retires each other record onto the kept one.** A
/// prism's front wall is three coplanar faces, each on its own plane
/// record; each holds the other two, so the run of the three keeps the
/// first's record in its face order and retires the other two, each with
/// the face it moves: the three wear one record. Red where the token
/// retires only one of the other records.
#[test]
fn a_run_retires_each_record_onto_the_kept_one() {
    let mut prism = prism_z::<f64>(
        &[
            (0.0, 0.0),
            (1.0, 0.0),
            (2.0, 0.0),
            (3.0, 0.0),
            (3.0, 1.0),
            (0.0, 1.0),
        ],
        0.0,
        1.0,
        tol(),
    );
    let wall = [
        prism.side_faces[0],
        prism.side_faces[1],
        prism.side_faces[2],
    ];
    let body = &mut prism.body;
    let record = |body: &Body<f64>, f: FaceKey| body.get_face(f).unwrap().surface;
    let records = wall.map(|f| record(body, f));
    assert!(
        records[0] != records[1] && records[1] != records[2] && records[0] != records[2],
        "the fixture's wall is three records: {records:?}"
    );
    let band = geom_core::Band::linear(tol()).unwrap();
    body.one_record_of_run(&wall, band, tol()).unwrap();
    assert_eq!(
        wall.map(|f| record(body, f)),
        [records[0]; 3],
        "the act leaves the three on the kept record"
    );
}

/// **A run's candidate is ruled out by a face the moving face carries
/// along** (`[topo.one-record.kept]`: each face that would move, with
/// its closure under same-record adjacency, is read). A prism's front
/// wall is three faces: `w0` level, `−3..1`; `w1` level, `1..1.25`; and
/// `w2` rising `2ε` over `1.25..5.25` (a kink of `0.5ε` per unit, Zero at
/// each edge). First `w2` and `w1` are left on one record, `w2`'s (`w1`
/// reads `0.125ε` off it). Then the run of `w0` and `w1`: `w0`'s record
/// comes first, and moving `w1` onto it carries `w2` with it, which
/// stands `2ε` off it at its far end, in band; the other record stands
/// `2.125ε` off `w0`'s far end, in band too. So no
/// record holds the run and it refuses. Red where the reading takes the
/// run's own faces only: `w1` alone reads `w0`'s record exactly, which
/// would then hold.
#[test]
fn a_face_carried_along_rules_a_run_candidate_out() {
    let d = 2.0 * tol().eps();
    let mut prism = prism_z::<f64>(
        &[
            (-3.0, 0.0),
            (1.0, 0.0),
            (1.25, 0.0),
            (5.25, d),
            (5.25, 1.0),
            (-3.0, 1.0),
        ],
        0.0,
        1.0,
        tol(),
    );
    let [w0, w1, w2] = [
        prism.side_faces[0],
        prism.side_faces[1],
        prism.side_faces[2],
    ];
    let body = &mut prism.body;
    let record = |body: &Body<f64>, f: FaceKey| body.get_face(f).unwrap().surface;
    let band = geom_core::Band::linear(tol()).unwrap();
    body.one_record_of_run(&[w2, w1], band, tol()).unwrap();
    assert_eq!(
        record(body, w1),
        record(body, w2),
        "w1 and w2 wear w2's record"
    );
    match body.one_record_of_run(&[w0, w1], band, tol()) {
        Err(crate::MergeCoplanarError::RunUnheld { undecided, .. }) => {
            assert!(undecided, "both records are passed over in band");
        }
        other => panic!("no record holds w0 with w1 and w2: {other:?}"),
    }
}
