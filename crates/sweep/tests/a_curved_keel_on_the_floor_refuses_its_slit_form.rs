//! **A curved keel resting on the floor refuses its slit form at its
//! ties.** A 270° partial revolve about `y` of the slab `0.5..3 × 1..2`,
//! less a 150° partial revolve of a V whose tip lies on its floor `y = 1`,
//! turned about `y`. The keel is a circular arc of radius 2 lying in the
//! floor, and the material about it is two wedges, floor | wall a and
//! wall b | floor (`crates/topo/README.md`, tier 3), so the floor carries
//! it as two coincident arcs: turned 60°, the V lies inside the slab's
//! 270° and the arcs are a zero-area ring of the floor; turned −20°, the
//! keel leaves through the slab's end face and they are a slit of its
//! outline. Either way the two arcs leave a shared end along one ray and
//! curve alike, and tier 3 refuses the tie (`TiedVertexUnread {
//! CurveAlike }`), whatever records the parting makes of them. The
//! split's twin is `a_curved_keel_in_the_plane`; a keel the floor holds
//! only part of builds ([`a_keel_across_the_floor_names_the_vs_keel_on_the_slabs_floor`]).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::PI;
use geom_core::{Affine3, Point2, Point3, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{finished, revolved_about_y};
use topo::{BooleanResult, subtract, transform_rigid};

fn tol() -> Tol {
    Tol::witness()
}

/// **Each turn refuses `ResultInvalid` with the arcs' ties alone**
/// (`TiedVertexUnread { CurveAlike }`). *Breaks if* tier 3 passes a
/// coincident curved tie, or the Boolean refuses anything else first.
#[test]
fn a_curved_keel_on_the_floor_refuses_its_slit_form() {
    let loop_of = |pts: &[(f64, f64)]| pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
    let slab = finished(
        "the slab",
        revolved_about_y(
            loop_of(&[(0.5, 1.0), (3.0, 1.0), (3.0, 2.0), (0.5, 2.0)]),
            Revolution::Partial(1.5 * PI),
            tol(),
        ),
        tol(),
    );
    for turn in [60.0, -20.0] {
        let what = format!("the V turned {turn}°");
        let v = revolved_about_y(
            loop_of(&[(1.7, 2.5), (2.0, 1.0), (2.3, 2.5)]),
            Revolution::Partial(150f64.to_radians()),
            tol(),
        );
        let turned =
            Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), f64::to_radians(turn));
        let v = transform_rigid(&v, &geom_core::test_support::rigid(&turned, tol())).unwrap();
        let got = subtract(&slab, &finished("the V", v, tol()), tol()).map(drop);
        assert!(
            matches!(
                &got,
                Err(topo::BooleanError::ResultInvalid { findings })
                    if !findings.as_slice().is_empty()
                        && findings.as_slice().iter().all(|e| matches!(
                            e,
                            topo::ValidationError::TiedVertexUnread {
                                cause: topo::TieRefused::CurveAlike,
                                ..
                            }
                        ))
            ),
            "{what}: {got:?}, not the arcs' ties alone"
        );
    }
}

/// **A keel across the whole floor divides it, and the arcs' row names
/// the V's keel and the slab's floor.** A 90° slab less the V turned
/// −30°, whose 150° spans past both of the slab's end faces: the keel
/// runs across the floor from end face to end face, and the parting
/// divides the floor into the inner and outer piece, each in a solid of
/// its own touching the other along the keel. The arcs' one edge–edge
/// record cites one `ArcOnFace` row, an edge of the V on a face of the
/// slab, the input cells whose carriers the parting read: the V's edge
/// at the keel's radius on the floor's plane, the slab's face on that
/// plane. *Breaks if* the row names a cell of the result, or another
/// cell of either input. Tier 3′ is not read: two curved solids in
/// reach are undecidable to the census
/// (`work/reachhold/boolean-door-runs-the-census-over-its-result.md`).
#[test]
fn a_keel_across_the_floor_names_the_vs_keel_on_the_slabs_floor() {
    let loop_of = |pts: &[(f64, f64)]| pts.iter().map(|&(x, y)| (Point2::new(x, y), 0.0)).collect();
    let slab = finished(
        "the slab",
        revolved_about_y(
            loop_of(&[(0.5, 1.0), (3.0, 1.0), (3.0, 2.0), (0.5, 2.0)]),
            Revolution::Partial(90f64.to_radians()),
            tol(),
        ),
        tol(),
    );
    let v = revolved_about_y(
        loop_of(&[(1.7, 2.5), (2.0, 1.0), (2.3, 2.5)]),
        Revolution::Partial(150f64.to_radians()),
        tol(),
    );
    let turned =
        Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), (-30f64).to_radians());
    let v = transform_rigid(&v, &geom_core::test_support::rigid(&turned, tol())).unwrap();
    let v = finished("the V", v, tol());
    let r = match subtract(&slab, &v, tol()) {
        Ok(BooleanResult::Body(r)) => r,
        other => panic!("{:?}, not a body", other.map(drop)),
    };
    assert_eq!(r.body.solids().count(), 2, "the floor's two pieces' solids");
    assert_eq!(topo::validate(&r.body), Ok(()), "tier 1");
    assert_eq!(topo::validate_geometric(&r.body, tol()), Ok(()), "tier 3");
    let pairs: Vec<_> = r
        .contacts()
        .rows()
        .iter()
        .filter(|c| matches!(c.kind(), topo::ContactKind::EdgeEdge(..)))
        .collect();
    let [pair] = pairs.as_slice() else {
        panic!("the arcs' record, {:?}", r.contacts());
    };
    let rows: Vec<_> = pair
        .cites
        .iter()
        .filter_map(|b| match b {
            topo::Backing::Decided(k) => Some(r.coincidences[k as usize]),
            topo::Backing::Carried { .. } => None,
        })
        .filter(|row| row.site == topo::DecisionSite::ArcOnFace)
        .collect();
    let [row] = rows.as_slice() else {
        panic!("{pair:?} cites no one row of the arc on the floor");
    };
    let [
        topo::RowCell::Input {
            input: topo::Operand::B,
            cell: topo::Cell::Edge(keel),
        },
        topo::RowCell::Input {
            input: topo::Operand::A,
            cell: topo::Cell::Face(floor),
        },
    ] = row.cells
    else {
        panic!("{row:?} is not an edge of the V on a face of the slab");
    };
    assert_eq!(row.relation, topo::Relation::OnCarrier, "{row:?}");
    let (from, to) = v
        .edge_vertices(keel)
        .unwrap_or_else(|| panic!("{keel:?} is no edge of the V"));
    for end in [from, to] {
        let p = topo::readback::vertex_point(&v, end).unwrap();
        assert!(
            (p.y - 1.0).abs() < 1e-9 && (p.x.hypot(p.z) - 2.0).abs() < 1e-9,
            "the row's edge {keel:?} ends at {p:?}, off the keel's circle"
        );
    }
    let pose = topo::readback::face_pose(&slab, floor)
        .unwrap_or_else(|e| panic!("{floor:?} is no plane face of the slab: {e:?}"));
    assert!(
        pose.axis.x.abs() < 1e-12
            && pose.axis.z.abs() < 1e-12
            && (pose.origin.y - 1.0).abs() < 1e-9,
        "the row's face {floor:?} is not the floor's plane: {pose:?}"
    );
}
