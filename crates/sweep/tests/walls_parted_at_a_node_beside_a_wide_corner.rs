//! **Two walls tangent at a node of one arc they share are parted there where
//! one of them goes more than half way round it**
//! (`topo::clearance::embedded`, `injective::arc_pencil`): a unit rod less
//! another that ends where the two axes meet, and a unit rod less one cut off
//! by an oblique plane through a point of its wall. The rod cut keeps the wall
//! around the hole, whose corner at the node is past a straight angle, and the
//! hole's own wall stands on the shared arc from the inside.
//!
//! Each pair of walls is asked alone, so that no other contact of the body
//! answers first.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_PI_2, FRAC_PI_3, TAU};

use geom::Surface;
use geom_core::{Affine3, Arc2, Point2, Point3, Tol, Vec3};
use profile::{Profile, RawLoop, Segment, SketchPlane};
use sweep::test_support::{brick, finished};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding, embedded};
use topo::{AtRestBody, FaceKey};

fn tol() -> Tol {
    Tol::witness()
}

/// The unit rod about `z` over `z ∈ [from, 3]`, its seam at azimuth `az`,
/// turned by `lean` about `x`.
fn rod(from: f64, az: f64, lean: f64) -> AtRestBody<f64> {
    let rim = RawLoop::new([(
        Point2::new(az.cos(), az.sin()),
        Segment::Arc(Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: 1.0,
            sweep: TAU,
        }),
    )]);
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![rim])
        .validate(tol())
        .unwrap();
    let extent = Extrusion::Distance {
        depth: 3.0 - from,
        side: ExtrudeSide::Along,
        slide: None,
    };
    let rod = extrude(&profile, extent, tol()).unwrap().body.into_body();
    moved(
        &finished("a rod", rod, tol()),
        &[
            Affine3::translation(Vec3::new(0.0, 0.0, from)),
            Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_x(), lean),
        ],
    )
}

fn moved(body: &AtRestBody<f64>, by: &[Affine3<f64>]) -> AtRestBody<f64> {
    by.iter().fold(body.clone(), |body, by| {
        let by = geom_core::test_support::rigid(by, tol());
        finished("moved", topo::transform_rigid(&body, &by).unwrap(), tol())
    })
}

type Built = Result<topo::boolean::BooleanResult<f64>, topo::boolean::BooleanError>;

fn body(r: Built) -> AtRestBody<f64> {
    r.unwrap().body().unwrap().body.clone()
}

/// The first rod's seam off the node, which is at azimuth zero, and on it.
const SEAM_OFF: f64 = 0.3;
const SEAM_ON: f64 = 0.0;

/// The unit rod about `z` less the rod at `angle` to it that ends where the
/// axes meet, the first's seam at azimuth `seam`.
fn less_a_branch(angle: f64, seam: f64) -> AtRestBody<f64> {
    body(topo::subtract(
        &rod(-3.0, seam, 0.0),
        &rod(0.0, 0.0, angle),
        tol(),
    ))
}

/// The unit rod about `z` less the unit rod about `y`, that one first cut off
/// by the plane through the ruling at `(1, 0, 0)` that opens at `omega` from
/// the wall there, the first rod's seam at azimuth `seam`.
fn less_a_rod_cut_off_at(omega: f64, seam: f64) -> AtRestBody<f64> {
    let block = finished(
        "the block",
        brick::<f64>((0.0, 8.0), (-8.0, 8.0), (-8.0, 8.0), tol()),
        tol(),
    );
    let block = moved(
        &block,
        &[
            Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), omega),
            Affine3::translation(Vec3::unit_x()),
        ],
    );
    let pin = body(topo::intersect(&rod(-3.0, 0.0, -FRAC_PI_2), &block, tol()));
    body(topo::subtract(&rod(-3.0, seam, 0.0), &pin, tol()))
}

/// **Every two walls of `body`, each asked alone, are `Embedded`**, and there
/// are `count` pairs. A pair takes under a hundred splits where it is read at
/// the node, and spends the 2,048 pairs of cells, or ends at the floor, where
/// it is not.
fn walls_are_parted(what: &str, body: &AtRestBody<f64>, count: usize) {
    let of = body.geometric();
    let walls: Vec<FaceKey> = of
        .body()
        .faces()
        .filter(|(_, f)| {
            matches!(
                of.body().get_surface(f.surface),
                Ok(Surface::Cylinder { .. })
            )
        })
        .map(|(k, _)| k)
        .collect();
    let band = geom_core::Band::linear(tol()).unwrap();
    let budgets = Budgets {
        max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 256,
    };
    let (mut asked, mut refused) = (0, Vec::new());
    for (i, &a) in walls.iter().enumerate() {
        for &b in &walls[i + 1..] {
            asked += 1;
            let got = embedded(&of, vec![a, b], band, budgets).verdict;
            if !matches!(got, Embedding::Embedded) {
                refused.push(format!("{a:?}, {b:?}: {got:?}"));
            }
        }
    }
    assert!(refused.is_empty(), "{what}: {}", refused.join("\n"));
    assert_eq!(asked, count, "{what}: pairs of walls");
}

/// **A rod's wall is parted from the two walls a branch taken out of it
/// leaves**, the branch square to it and at 60°. Red (the pairs spend the
/// budget) if the pencil is not asked beside a face not presented.
#[test]
fn a_rods_wall_is_parted_from_a_branch_taken_out_of_it() {
    for angle in [FRAC_PI_2, FRAC_PI_3] {
        walls_are_parted(&format!("{angle}"), &less_a_branch(angle, SEAM_OFF), 3);
    }
}

/// **A rod's wall is parted from the two walls a rod cut off at a slant
/// leaves in it**, the cut opening at 5° and at 2.8° from the wall: each is
/// a sliver between the shared arc and the cut's ellipse. Red as above.
#[test]
fn a_rods_wall_is_parted_from_a_rod_cut_off_at_a_slant() {
    for omega in [5f64, 2.8] {
        let cut = less_a_rod_cut_off_at(omega.to_radians(), SEAM_OFF);
        walls_are_parted(&format!("{omega} degrees"), &cut, 3);
    }
}

/// **A rod whose seam ends at the node is parted from the same walls**, a
/// branch's and a slanted rod's: the wall's corner beside the shared arc has
/// the seam for its other edge, and the wall goes on past it. Red (the pairs
/// spend the budget) if the node is read only where two edges of each face
/// end at it.
#[test]
fn a_rods_wall_is_parted_where_its_own_seam_ends_at_the_node() {
    for angle in [FRAC_PI_2, FRAC_PI_3] {
        walls_are_parted(&format!("{angle}"), &less_a_branch(angle, SEAM_ON), 3);
    }
    for omega in [5f64, 2.8] {
        let cut = less_a_rod_cut_off_at(omega.to_radians(), SEAM_ON);
        walls_are_parted(&format!("{omega} degrees"), &cut, 3);
    }
}
