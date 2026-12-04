//! **A token retires each record onto its kept record with its own
//! reading.**

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;

use super::{ReadOn, Reading};
use crate::body::Body;
use crate::entity::FaceKey;
use crate::test_support_fixtures::prism_z;

fn tol() -> Tol {
    Tol::witness()
}

/// **A run's token retires each other record onto the kept one, each
/// with its own reading.** A prism's front wall is three coplanar faces,
/// each on its own plane record; the run of the three keeps the first's
/// record (none is worn outside the run) and retires the other two, each
/// with the face it moves and its own reading: that face against the
/// kept one, restated with no reading behind it (the merge's margins
/// decided the run). Acted on, the three wear one record.
#[test]
fn a_run_retires_each_record_onto_the_kept_one_with_its_own_reading() {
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
        .run_token(&wall)
        .unwrap()
        .expect("the run wears three records");
    assert_eq!(token.kept(), records[0], "the first face's record is kept");
    let retired: Vec<_> = token
        .retired()
        .iter()
        .map(|r| {
            let Reading::Unread(ReadOn { faces, records }) = r.reading() else {
                panic!("a run's record is retired restated: {r:?}")
            };
            (
                r.record,
                r.moved.iter().copied().collect::<Vec<_>>(),
                (*faces, *records),
            )
        })
        .collect();
    assert_eq!(
        retired,
        vec![
            (
                records[1],
                vec![wall[1]],
                ([wall[0], wall[1]], [records[0], records[1]])
            ),
            (
                records[2],
                vec![wall[2]],
                ([wall[0], wall[2]], [records[0], records[2]])
            ),
        ],
        "each other record retires with its own face and its own reading"
    );
    body.one_record_of_run(&wall, tol()).unwrap();
    assert_eq!(
        wall.map(|f| record(body, f)),
        [records[0]; 3],
        "the act leaves the three on the kept record"
    );
}
