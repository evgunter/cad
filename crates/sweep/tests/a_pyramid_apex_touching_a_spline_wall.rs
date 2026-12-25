//! **A pyramid's apex touching a loft's planar NURBS wall, and nothing
//! else meeting.** The loft is three 2 × 2 squares at `z = 0, 1, 2`
//! skinned at v-degree 2, straight or with the middle one offset `0.3`
//! in x, so its wall `y = −1` is a planar NURBS face either way (`V = 8`:
//! every section is a unit-area translate). The pyramid stands its
//! 1 × 1 base in `y = −2` and its apex on the wall at `(0, −1, 1)`
//! (`V = 1/3`).
//!
//! No edge crosses, so every op takes the containment fallback, and the
//! apex is placed on the wall as an end of its four edges: in the trim,
//! by the in-trim foot its distance was decided Zero from. That decision
//! is the one the apex's vertex–face record cites, and under ∪ the
//! record survives into the result (two solids touching at the apex), so
//! a placement that recorded it with no margin refuses the union at
//! `ops::cite_rows`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::{ProfileLoop, RawLoop};
use sweep::test_support::{finished, stacked_at};
use topo::test_support::meeting::{Pose, posed_pyramid};
use topo::{AtRestBody, Backing, BooleanResult, DecisionSite, Relation};

use crate::common::op_census::{Run, Unmeasured, band, result_volume, six_runs};

fn tol() -> Tol {
    Tol::witness()
}

/// The loft, its middle square offset `dx` in x.
fn loft(dx: f64) -> AtRestBody<f64> {
    let sections: Vec<Vec<ProfileLoop<f64>>> = [0.0, dx, 0.0]
        .into_iter()
        .map(|dx| {
            vec![ProfileLoop::polygon(
                [(-1.0, -1.0), (1.0, -1.0), (1.0, 1.0), (-1.0, 1.0)]
                    .into_iter()
                    .map(|(x, y)| Point2::new(dx + x, y)),
            )]
        })
        .collect();
    let body = sweep::test_support::loft_body_on_nets::<f64>(
        &sections,
        &stacked_at(&[0.0, 1.0, 2.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol(),
    )
    .expect("the loft skins")
    .body
    .into_body();
    finished("the loft", body, tol())
}

/// The pyramid, its apex on the wall.
fn pyramid() -> AtRestBody<f64> {
    let base = [
        [-0.5, -2.0, 1.5],
        [0.5, -2.0, 1.5],
        [0.5, -2.0, 0.5],
        [-0.5, -2.0, 0.5],
    ];
    posed_pyramid(&base, [0.0, -1.0, 1.0], &Pose::rest(), tol())
}

/// **Every op builds, and the union's apex record cites its foot**: ∪
/// in either order is the two operands touching at the apex (two
/// closed solids, `V = 8 + 1/3`) and carries one vertex–face record,
/// the apex on the loft's NURBS wall, citing a decided `OnCarrier` row
/// of its own op; ∩ is empty; ∖ is the minuend. Each is held to
/// `V(O ∩ B) = 0`.
#[test]
fn every_op_builds_with_the_apex_record_citing_its_foot() {
    let (vo, vb) = (8.0, 1.0 / 3.0);
    let apex = pyramid();
    for (name, dx) in [("the straight loft", 0.0), ("the offset loft", 0.3)] {
        let wall = loft(dx);
        for Run { op, keep, got, .. } in six_runs(&wall, &apex) {
            let what = format!("{name} / {op}");
            let r = got.unwrap_or_else(|e| panic!("{what}: builds, refused {e:?}"));
            if let BooleanResult::Body(b) = &r {
                topo::validate_closed(&b.body)
                    .unwrap_or_else(|e| panic!("{what}: a closed body: {e:?}"));
                let want = if op.contains('∪') { 2 } else { 1 };
                assert_eq!(b.body.solids().count(), want, "{what}: solids");
                if op.contains('∪') {
                    let records = b.contacts();
                    let vf: Vec<_> = records.vertex_face().collect();
                    assert_eq!(
                        (records.len(), vf.len()),
                        (1, 1),
                        "{what}: one record, the apex on the wall: {records:?}"
                    );
                    let (_, face) = vf[0];
                    assert_eq!(
                        b.body.face_surface(face).map(geom::Surface::kind),
                        Ok(geom::SurfaceKind::Nurbs),
                        "{what}: the record's face is the NURBS wall"
                    );
                    let cites: Vec<Backing> = records.rows()[0].cites.iter().collect();
                    let [Backing::Decided(k)] = cites[..] else {
                        panic!("{what}: the record cites one decision of its op: {cites:?}")
                    };
                    let row = &b.coincidences[k as usize];
                    assert_eq!(
                        (row.relation, row.site),
                        (Relation::OnCarrier, DecisionSite::VertexFusion),
                        "{what}: the cited row puts the apex on the wall's carrier"
                    );
                }
            }
            let (v, pad) = result_volume(&format!("{what}: the result"), &r, &Unmeasured::new(&[]))
                .expect("a result no pin names is measured");
            topo::test_support::assert_volume_near(
                &format!("{what}: V(O ∩ B) against the closed form"),
                keep.meet(vo, vb, v),
                pad,
                0.0,
                band(0.0),
            );
        }
    }
}
