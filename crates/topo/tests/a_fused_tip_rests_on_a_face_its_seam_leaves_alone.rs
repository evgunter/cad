//! **A vertex a zip fused keeps its rest on a face the seam does not
//! bound.** Two pyramids hanging inside a plate, both with their apex at
//! `MEET` on its top, cross one another. Cut one after the other, they
//! make one hollow whose tip is the two apexes fused, and the tip rests
//! inside the top, a face neither pyramid cuts. The result holds that
//! touch as a record (`docs/DESIGN.md` `[topology.records]`: "Touching is
//! always recorded"), and tier 3′ refuses the body without it.
//!
//! Where the seam does bound the face, the vertex is a corner of it and
//! there is no touch to record.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common;

use common::meeting::{MEET, PLATE, Pose, apex_pyramid, at, corners, posed_box, posed_pyramid};
use geom_core::{Band, Tol};
use topo::{
    AtRestBody, BooleanError, BooleanResult, Cell, CensusContact, ContactRecords, FinishedBody,
    ValidationError, readback, subtract, union, validate_pseudomanifold,
};

fn t() -> Tol {
    Tol::witness()
}

fn built(what: &str, r: Result<BooleanResult<f64>, BooleanError>) -> AtRestBody<f64> {
    match r {
        Ok(BooleanResult::Body(r)) => r.body,
        other => panic!("{what}: {:?}", other.map(|_| ())),
    }
}

fn plate(pose: &Pose) -> AtRestBody<f64> {
    posed_box("the plate", PLATE, pose, t())
}

/// The two crossing pyramids hanging from [`MEET`].
fn hanging(pose: &Pose) -> [AtRestBody<f64>; 2] {
    [corners(120.0, -0.5, 0.4), corners(130.0, -0.6, 0.5)].map(|b| apex_pyramid(&b, pose, t()))
}

/// A bar cutting the plate's top in two, clear of the pyramids.
fn bar(x: (f64, f64), pose: &Pose) -> AtRestBody<f64> {
    posed_box("the bar", [x, (-0.5, 2.5), (0.8, 1.5)], pose, t())
}

/// A cell of a record as this file names it: a vertex by whether it is at
/// [`MEET`], a face by whether `MEET` lies strictly inside it and it is
/// the top's.
fn named(body: &AtRestBody<f64>, pose: &Pose, cell: Cell) -> &'static str {
    let meet = pose.at(MEET);
    let band = Band::linear(t()).unwrap();
    let up = pose.at([MEET[0], MEET[1], MEET[2] + 1.0]) - meet;
    match cell {
        Cell::Vertex(v) if at(readback::vertex_point(body, v).unwrap()) == at(meet) => "tip",
        Cell::Face(f)
            if matches!(body.face_surface(f), Ok(geom::Surface::Plane { frame, .. })
                if frame.axis().cross(up).norm() < 1e-9)
                && matches!(
                    topo::test_support::point_in_face(body, f, meet, band),
                    Ok(Some(true))
                ) =>
        {
            "top"
        }
        _ => "other",
    }
}

/// The records of `body`, each by its cells' names, sorted.
fn records(body: &AtRestBody<f64>, pose: &Pose) -> Vec<[&'static str; 2]> {
    let mut out: Vec<_> = FinishedBody::records(body)
        .rows()
        .iter()
        .map(|r| r.record.cells().map(|c| named(body, pose, c)))
        .collect();
    out.sort_unstable();
    out
}

/// `body` holds exactly `want`, passes tier 3′ on its records, and
/// without them is refused for a tip resting on the top.
fn rests(what: &str, body: &AtRestBody<f64>, pose: &Pose, want: &[[&'static str; 2]]) {
    assert_eq!(records(body, pose), want, "{what}: the records");
    assert_eq!(
        validate_pseudomanifold(body, FinishedBody::records(body), t()),
        Ok(()),
        "{what}: tier 3′ on its records"
    );
    let bare = validate_pseudomanifold(body, &ContactRecords::default(), t())
        .expect_err("a touch no record backs");
    assert!(
        bare.iter().any(|e| matches!(
            e,
            ValidationError::UnrecordedContact {
                contact: CensusContact::VertexOnFace { vertex, face },
                ..
            } if named(body, pose, Cell::Vertex(*vertex)) == "tip"
                && named(body, pose, Cell::Face(*face)) == "top"
        )),
        "{what}: without its records the tip's rest is refused: {bare:?}"
    );
}

/// The plate less one pyramid less the other, in either order: the tip
/// rests on the top, once.
#[test]
fn two_pits_fused_at_their_tips_rest_on_the_top() {
    let pose = &Pose::rest();
    let [p, q] = hanging(pose);
    for (what, first, second) in [("p then q", &p, &q), ("q then p", &q, &p)] {
        let pit = built(what, subtract(&plate(pose), first, t()));
        let body = built(what, subtract(&pit, second, t()));
        rests(what, &body, pose, &[["tip", "top"]]);
    }
}

/// The second cut also divides the top: the record lands on the piece
/// that holds the tip.
#[test]
fn the_rest_lands_on_the_piece_of_a_divided_top_that_holds_the_tip() {
    let pose = &Pose::rest();
    let [p, q] = hanging(pose);
    let pit = built("the pit", subtract(&plate(pose), &p, t()));
    for x in [(0.3, 0.6), (2.2, 2.5)] {
        let what = format!("a bar over x {x:?}");
        let tool = built(&what, union(&q, &bar(x, pose), t()));
        let body = built(&what, subtract(&pit, &tool, t()));
        rests(&what, &body, pose, &[["tip", "top"]]);
    }
}

/// An arch standing on the top at `MEET`, over a pit there, united with
/// two pyramids hanging at `MEET`, one of them across the pit: the pit's
/// tip is fused and the arch's is not, and each rests on the top and on
/// the other.
#[test]
fn a_union_fusing_a_pits_tip_keeps_its_rest_beside_an_arch() {
    let pose = &Pose::rest();
    let tet = |b: [[f64; 3]; 3]| apex_pyramid(&b, pose, t());
    let one = built(
        "the arch",
        union(&plate(pose), &tet(corners(60.0, 0.5, 0.4)), t()),
    );
    let both = built(
        "the pit",
        subtract(&one, &tet(corners(120.0, -0.5, 0.4)), t()),
    );
    let two = built(
        "two hanging",
        union(
            &tet(corners(200.0, -0.6, 0.5)),
            &tet(corners(110.0, -0.6, 0.5)),
            t(),
        ),
    );
    let body = built("the union", union(&two, &both, t()));
    rests(
        "the union",
        &body,
        pose,
        &[["tip", "tip"], ["tip", "top"], ["tip", "top"]],
    );
}

/// **A fused vertex the seam puts on the face's boundary records
/// nothing**: a pyramid with its apex at `MEET` on the top opens the top
/// out to the plate's side, so the apex is a corner of what is left of
/// it. Alone, and with a bar that divides the rest of the top.
#[test]
fn a_fused_corner_of_the_face_records_no_rest() {
    let pose = &Pose::rest();
    let open = posed_pyramid(
        &[
            [-1.0, 4.0, 0.8],
            [-1.0, 4.0, 1.2],
            [-1.0, -2.0, 1.2],
            [-1.0, -2.0, 0.8],
        ],
        MEET,
        pose,
        t(),
    );
    let with_bar = built("a bar", union(&open, &bar((2.2, 2.5), pose), t()));
    for (what, tool) in [("alone", &open), ("beside a bar", &with_bar)] {
        let body = built(what, subtract(&plate(pose), tool, t()));
        assert!(
            body.vertex_points()
                .any(|(_, p)| at(p) == at(pose.at(MEET))),
            "{what}: the apex is a vertex of the result"
        );
        assert_eq!(records(&body, pose), Vec::<[&str; 2]>::new(), "{what}");
        assert_eq!(
            validate_pseudomanifold(&body, &ContactRecords::default(), t()),
            Ok(()),
            "{what}: nothing touches"
        );
    }
}

/// **A tip off the top records nothing**: both pyramids' apexes a hundred
/// zero bands under the top leave a hollow clear of it, and both a
/// hundredth over it open the top.
#[test]
fn tips_off_the_top_record_no_rest() {
    let pose = &Pose::rest();
    let off = 100.0 * Band::linear(t()).unwrap().zero();
    for (what, dz) in [("under", -off), ("over", 0.01)] {
        let apex = [MEET[0], MEET[1], MEET[2] + dz];
        let [p, q] = [corners(120.0, -0.5, 0.4), corners(130.0, -0.6, 0.5)].map(|b| {
            let mut base = b.map(|c| [0, 1, 2].map(|k| apex[k] + c[k]));
            base.reverse();
            posed_pyramid(&base, apex, pose, t())
        });
        let pit = built(what, subtract(&plate(pose), &p, t()));
        let body = built(what, subtract(&pit, &q, t()));
        assert_eq!(FinishedBody::records(&body).len(), 0, "{what}");
        assert_eq!(
            validate_pseudomanifold(&body, &ContactRecords::default(), t()),
            Ok(()),
            "{what}: nothing touches"
        );
    }
}
