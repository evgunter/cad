//! **A token retires each record onto its kept record.**

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;

use crate::body::Body;
use crate::entity::FaceKey;
use crate::test_support_fixtures::prism_z;

fn tol() -> Tol {
    Tol::witness()
}

fn band() -> geom_core::Band {
    geom_core::Band::linear(tol()).unwrap()
}

/// **A run's token retires each other record onto the kept one.** A
/// prism's front wall is three coplanar faces,
/// each on its own plane record; the run of the three keeps the first's
/// record (none is worn outside the run) and retires the other two, each
/// with the face it moves. Acted on, the three wear one record. Red
/// where the token retires only one of the other records.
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
    let token = body
        .run_token(&wall, band())
        .expect("every face of the wall lies on every record")
        .expect("the run wears three records");
    assert_eq!(token.kept(), records[0], "the first face's record is kept");
    let retired: Vec<_> = token
        .retired()
        .map(|(record, moved)| (record, moved.iter().copied().collect::<Vec<_>>()))
        .collect();
    assert_eq!(
        retired,
        vec![(records[1], vec![wall[1]]), (records[2], vec![wall[2]])],
        "each other record retires with its own face"
    );
    body.one_record_of_run(&wall, band(), tol()).unwrap();
    assert_eq!(
        wall.map(|f| record(body, f)),
        [records[0]; 3],
        "the act leaves the three on the kept record"
    );
}
