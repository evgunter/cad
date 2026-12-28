//! **A swept line edge's carrier ends at the edge's own vertices**: the
//! carrier read at its two stored parameters is where the edge's two
//! vertices are, to rounding at `f64`. The carrier's far parameter is
//! the profile line's recorded length, so a line recorded with a length
//! its two points do not have goes red here.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Point2, Tol};
use profile::test_support::bulge_loop;
use profile::{ConstructedLoop, ConstructedProfile, Open, Profile, SketchPlane, Start};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::Body;

fn tol() -> Tol {
    Tol::witness()
}

/// The largest distance of a line edge's carrier, read at its stored
/// parameters, from the edge's vertices (whichever way round the edge
/// stores them), with the edge it is on.
fn worst_end_miss(body: &Body<f64>) -> (f64, String) {
    let mut worst = (0.0_f64, String::from("none"));
    let mut lines = 0;
    for view in body.edge_views() {
        let key = view.key();
        let Some(curve) = view.certified() else {
            continue;
        };
        if curve.carrier().as_line().is_none() {
            continue;
        }
        lines += 1;
        let (t0, t1) = curve.params();
        let (c0, c1) = (curve.carrier().eval(t0), curve.carrier().eval(t1));
        let (v0, v1) = body.edge_vertices(key).expect("a live edge");
        let p0 = topo::readback::vertex_point(body, v0).expect("a live vertex");
        let p1 = topo::readback::vertex_point(body, v1).expect("a live vertex");
        let along = (c0 - p0).norm().max((c1 - p1).norm());
        let against = (c0 - p1).norm().max((c1 - p0).norm());
        let miss = along.min(against);
        if miss > worst.0 {
            worst = (
                miss,
                format!("{key:?}: carrier [{c0:?}, {c1:?}], vertices [{p0:?}, {p1:?}]"),
            );
        }
    }
    assert!(lines > 0, "the body has line edges");
    worst
}

fn slab_ends_at_its_vertices(what: &str, lp: ConstructedLoop<f64>) {
    let profile = ConstructedProfile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .expect("the loop validates");
    profile_slab_ends_at_its_vertices(what, &profile);
}

fn profile_slab_ends_at_its_vertices(what: &str, profile: &profile::ValidatedProfile<f64>) {
    let slab = extrude(
        profile,
        Extrusion::Distance {
            depth: 1.0,
            side: ExtrudeSide::Along,
        },
        tol(),
    )
    .expect("the slab extrudes");
    let (miss, at) = worst_end_miss(&slab.body);
    assert!(
        miss < 1e-12,
        "{what}: a line edge's carrier misses its vertices by {miss:e} ({at})"
    );
}

/// A corner filleted with its arrival side bound direction first and
/// then position, a stated leg after it: the leg's stored segment starts
/// at the fillet's far tangent point, short of the point the leg's
/// length is measured from.
#[test]
fn a_stated_leg_after_a_fillet_bound_direction_first() {
    let t = tol();
    let (east, north) = (0.0_f64, core::f64::consts::FRAC_PI_2);
    let lp = Open
        .at(Point2::new(-1.0, -1.0))
        .angle(east, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .angle(north, t)
        .unwrap()
        .at(Point2::new(1.0, 0.0), t)
        .unwrap()
        .line(0.5, t)
        .unwrap()
        .line_to(Point2::new(-1.0, 0.5), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap();
    slab_ends_at_its_vertices("direction first", lp.loop_);
}

/// The same corner bound position first.
#[test]
fn a_stated_leg_after_a_fillet_bound_position_first() {
    let t = tol();
    let (east, north) = (0.0_f64, core::f64::consts::FRAC_PI_2);
    let lp = Open
        .at(Point2::new(-1.0, -1.0))
        .angle(east, t)
        .unwrap()
        .fillet(0.25, t)
        .unwrap()
        .at(Point2::new(1.0, 0.0), t)
        .unwrap()
        .angle(north, t)
        .unwrap()
        .line(0.5, t)
        .unwrap()
        .line_to(Point2::new(-1.0, 0.5), t)
        .unwrap()
        .line_to(Start, t)
        .unwrap();
    slab_ends_at_its_vertices("position first", lp.loop_);
}

/// A table whose bottom side is three collinear pieces, entered at a
/// vertex inside it, so the run the sweep joins them into closes
/// through the seam: the joined wall's rims span the whole side. Red
/// when a run keeps its first member's length, or sums only some.
#[test]
fn a_run_of_collinear_sides_through_the_seam() {
    let corners = [
        (1.0, 0.0),
        (1.75, 0.0),
        (2.0, 0.0),
        (2.0, 1.0),
        (0.0, 1.0),
        (0.0, 0.0),
    ];
    let lp = bulge_loop(
        corners
            .into_iter()
            .map(|(x, y)| (Point2::new(x, y), 0.0))
            .collect(),
    );
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(tol())
        .expect("the table validates");
    profile_slab_ends_at_its_vertices("a run through the seam", &profile);
}
