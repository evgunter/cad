//! **A ball against a donut, through the carried lane onto a torus
//! face.** The ball (radius 1/2, poled along `y`) and the donut
//! (`R = 0.6`, `r = 0.2`, revolved about `y`) at placements of the germ
//! row (`work/sect/torus-germ-pairs-have-no-section-frame.md`):
//!
//! - the donut turned 0.7 rad about `x` and moved to `(0.1, 0.35, 0.2)`
//!   (ball ∪ donut): a carried chord closes a ring on a torus face
//!   (`RingClosure::Chord` on the torus's ring path);
//! - the ball turned 1.1 rad about `(0.3, 1, 0.2)` and moved to
//!   `(0.42, −0.15, 0.3)` (donut ∪ ball): a spline edge in the run of a
//!   torus ring (`run_loop_arcs` on the torus);
//! - the donut turned 0.9 rad about `(1, 1, 0)` and moved to
//!   `(0.05, 0.1, 0.02)`, ∪ in both member orders: the ball cuts both
//!   tube circles of its meridian, two curves about the donut's axis
//!   that no plane or meridian tells apart; each germ's component is its
//!   site's foot on the carried section.
//!
//! Each union builds, its chorded sphere and torus faces measured
//! through the rotational lane.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::common::germ_pair;
use crate::conic_edge_curved_face::ball as through_the_wall;
use crate::revolve_common::{axis_y, validated};
use geom::SurfaceKind;
use geom_core::{Affine3, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, SketchPlane, test_support::bulge_loop};
use sweep::test_support::finished;
use sweep::{Revolution, RevolveAxis, revolve};
use topo::{AtRestBody, Body, BooleanError};

fn ball() -> Body<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(0.0, -0.5), 1.0),
        (Point2::new(0.0, 0.5), 0.0),
    ]);
    let vp = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    revolve(&vp, axis, Revolution::Full, Tol::witness())
        .unwrap()
        .body
        .into_body()
}

fn donut() -> Body<f64> {
    let lp = bulge_loop(vec![
        (Point2::new(0.6, -0.2), 1.0),
        (Point2::new(0.6, 0.2), 1.0),
    ]);
    revolve(
        &validated(vec![lp]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body()
}

/// `b` turned by `angle` about `axis` through the origin, then moved by `t`.
fn placed(b: &Body<f64>, axis: Vec3<f64>, angle: f64, t: Vec3<f64>) -> AtRestBody<f64> {
    let tol = Tol::witness();
    let turned = topo::transform_rigid(
        b,
        &geom_core::test_support::rigid(
            &Affine3::rotation_about_axis(Point3::new(0.0, 0.0, 0.0), axis, angle),
            tol,
        ),
    )
    .unwrap();
    let moved =
        topo::transform_rigid(&turned, &geom_core::RigidMotion::translation(t).unwrap()).unwrap();
    finished("the placed operand", moved, tol)
}

/// Where a run ends: `"builds"` for one seamed solid, else its refusal.
fn outcome(got: &Result<topo::BooleanResult<f64>, BooleanError>) -> String {
    match got {
        Ok(r)
            if matches!(
                r.body().map(|b| b.kind),
                Some(topo::BooleanResultKind::Seamed)
            ) =>
        {
            "builds".to_owned()
        }
        Ok(r) => format!("{:?}", r.body().map(|b| b.kind)),
        Err(e) => format!("{e:?}"),
    }
}

/// The ring's operands: the ball at the origin, and the donut turned
/// `0.7` about `x` and moved to `(0.1, 0.35, 0.2)`.
fn the_ring() -> (AtRestBody<f64>, AtRestBody<f64>) {
    let origin = Vec3::new(0.0, 0.0, 0.0);
    (
        placed(&ball(), Vec3::unit_x(), 0.0, origin),
        placed(&donut(), Vec3::unit_x(), 0.7, Vec3::new(0.1, 0.35, 0.2)),
    )
}

/// **A ball against a donut at four placements builds**: each union's
/// chorded sphere faces and its torus faces measure through the
/// rotational lane, the torus ring's face and the faces of a ring's run
/// alike. No body here is held to a volume of its own
/// (`work/spiricarm/the-general-pose-torus-germ-unions-that-build-have-no-volume-truth.md`).
#[test]
fn a_ball_against_a_donut_carries_onto_the_torus_and_builds() {
    let tol = Tol::witness();
    let origin = Vec3::new(0.0, 0.0, 0.0);
    let (ball0, ring) = the_ring();
    let donut0 = placed(&donut(), Vec3::unit_x(), 0.0, origin);
    let about = placed(
        &donut(),
        Vec3::new(1.0, 1.0, 0.0),
        0.9,
        Vec3::new(0.05, 0.1, 0.02),
    );
    let got: Vec<(&str, String, Option<String>)> = [
        (
            "a carried chord closing a ring on a torus face",
            &ball0,
            &ring,
        ),
        (
            "a spline edge in a torus ring's run",
            &donut0,
            &moved_ball(),
        ),
        ("two curves about the axis, ball ∪ donut", &ball0, &about),
        ("two curves about the axis, donut ∪ ball", &about, &ball0),
    ]
    .into_iter()
    .map(|(what, x, y)| {
        let r = topo::union(x, y, tol);
        (
            what,
            outcome(&r),
            crate::germ_torus_components::union_floor(&r, x, y),
        )
    })
    .collect();
    for (what, end, floor) in &got {
        assert_eq!(end, "builds", "{what}: {got:#?}");
        assert!(floor.is_none(), "{what}: {floor:?}");
    }
}

/// The spline edge's placement: the ball turned 1.1 rad about
/// `(0.3, 1, 0.2)` and moved to `(0.42, −0.15, 0.3)`, against the donut at
/// the origin.
fn moved_ball() -> AtRestBody<f64> {
    placed(
        &ball(),
        Vec3::new(0.3, 1.0, 0.2),
        1.1,
        Vec3::new(0.42, -0.15, 0.3),
    )
}

/// The certified enclosure at the pinned resolution, its bracket
/// carried: at ε 1e-6 a body here stops at the floor short of a met
/// number, and inclusion–exclusion reads the bracket either way.
fn bracket(what: &str, body: &AtRestBody<f64>) -> (f64, f64) {
    let tol = Tol::witness();
    let v = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
        .unwrap_or_else(|e| panic!("{what}: the volume: {e:?}"))
        .enclosure;
    (v.volume, v.volume_pad)
}

/// **The operands' certified volumes bracket their closed forms**: the
/// donut's `2π²Rr²` (`R = 0.6`, `r = 0.2`) and the ball's `π/6`, so the
/// inclusion–exclusion oracle reads against operands that are right.
/// Returns each `(volume, pad)`.
fn operands_at_their_closed_forms(
    o: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
) -> ((f64, f64), (f64, f64)) {
    use std::f64::consts::PI;
    let read = |what: &str, body, closed: f64| {
        let (v, pad) = bracket(what, body);
        assert!(
            (v - closed).abs() <= pad + 1e-9 * closed,
            "{what}: V = {v} ± {pad:e}, closed form {closed}"
        );
        (v, pad)
    };
    (
        read("the donut", o, 2.0 * PI * PI * 0.6 * 0.2 * 0.2),
        read("the ball", b, PI / 6.0),
    )
}

/// One op: its name, what it keeps, and its outcome.
type Op = (
    &'static str,
    crate::common::op_census::Keep,
    Result<topo::BooleanResult<f64>, BooleanError>,
);

/// Each op builds a body that passes tier 3′ (or leaves only pairs the
/// census cannot decide), and the ops agree on one `V(O ∩ B)` within
/// `[0, min(V(donut), V(ball))]` by inclusion–exclusion against the
/// operands' certified volumes
/// ([`crate::common::op_census::assert_one_meet`]). The pose has no
/// independent volume, so the agreement is the oracle.
fn every_op_meets_once(ops: &[Op], o: &AtRestBody<f64>, b: &AtRestBody<f64>) {
    use crate::common::op_census::assert_one_meet;
    use topo::{BooleanResult, ValidationError};
    let tol = Tol::witness();
    let ((vo, pad_o), (vb, pad_b)) = operands_at_their_closed_forms(o, b);
    let mut implied = Vec::new();
    for (op, keep, got) in ops {
        let r = got
            .as_ref()
            .unwrap_or_else(|e| panic!("{op}: builds: {e:?}"));
        let BooleanResult::Body(body) = r else {
            panic!("{op}: an empty result where the operands overlap");
        };
        let (v, pad) = bracket(op, &body.body);
        implied.push((*op, keep.meet(vo, vb, v), pad));
        let t3p = topo::validate_pseudomanifold(&body.body, body.contacts(), tol);
        let held = t3p.as_ref().map_or_else(
            |es| {
                es.iter()
                    .all(|e| matches!(e, ValidationError::CensusUndecidable { .. }))
            },
            |()| true,
        );
        assert!(held, "{op}: tier 3′ {t3p:?}");
    }
    assert_one_meet(
        "the moved ball and the donut",
        &implied,
        vo,
        pad_o + pad_b,
        vb,
    );
}

/// **The spline edge's placement, under every op**: a section loop lies
/// inside the one-band ball and the one-band donut, and its cut-in leaves
/// strut rings on the donut's torus face that no path places. Each is
/// read by its pierce point in the new face (`chord_join::strut_in_run`).
///
/// - **Donut first, ∪, ∩ and ∖** — the item's stop
///   (`work/lathe/a-section-loop-inside-two-one-band-curved-faces-refuses-at-the-section-certificate.md`):
///   on main each refuses `RingHomingAmbiguous` at the torus face's strut
///   ring 6v1.
/// - **Ball first, ∪, ∩ and ∖** — a regression guard: these build on main
///   too.
///
/// All six are held to tier 3′ and to one `V(O ∩ B)` by
/// inclusion–exclusion, so the donut-first bodies are checked against the
/// ball-first ones, and the operands' certified volumes are held to
/// their closed forms. At ε 1e-12 the ops run from about 13 minutes to
/// past 20 each, so there this row reads only the operands' volumes, and
/// [`the_spline_edge_placement_under_every_op_at_the_least_eps`] holds the six
/// ops, `#[ignore]`d: the nightly's full-suite coverage
/// (`scripts/full-suite-coverage.py`) requires every listed row reported
/// at every ε, so an `-E` exclusion of this row at 1e-12 would leave it
/// unreported there.
#[test]
fn the_spline_edge_placement_under_every_op() {
    if Tol::witness().eps() == test_utils::least_eps() {
        // The operands only: the ops are the ignored sibling's.
        let o = placed(&donut(), Vec3::unit_x(), 0.0, Vec3::new(0.0, 0.0, 0.0));
        operands_at_their_closed_forms(&o, &moved_ball());
        return;
    }
    every_op();
}

/// **[`the_spline_edge_placement_under_every_op`] at the least ε**,
/// ignored: at ε 1e-12 the donut-first ∪ and ∖ built in 943 s and 774 s
/// (release), the ∩ ran past 1200 s, and the ball-first three past 300 s
/// each, on main as here
/// (`work/lathe/the-ball-donut-spline-placements-ops-run-for-many-minutes-at-1e-12.md`).
/// Run it with `CAD_TOLERANCE_EPS` set to `.config/least-eps`.
#[test]
#[ignore = "each op ran 13 to 20+ minutes near the least ε, at 1e-12: work/lathe/the-ball-donut-spline-placements-ops-run-for-many-minutes-at-1e-12.md"]
fn the_spline_edge_placement_under_every_op_at_the_least_eps() {
    assert_eq!(
        test_utils::eps_row(Tol::witness().eps()),
        "least",
        "this row is its sibling's least-ε reading: run it with CAD_TOLERANCE_EPS set to \
         .config/least-eps"
    );
    every_op();
}

fn every_op() {
    use crate::common::op_census::Keep;
    let tol = Tol::witness();
    let o = placed(&donut(), Vec3::unit_x(), 0.0, Vec3::new(0.0, 0.0, 0.0));
    let b = moved_ball();
    let ops = [
        ("O∪B", Keep::Union, topo::union(&o, &b, tol)),
        ("O∩B", Keep::Meet, topo::intersect(&o, &b, tol)),
        ("O∖B", Keep::OLessB, topo::subtract(&o, &b, tol)),
        ("B∪O", Keep::Union, topo::union(&b, &o, tol)),
        ("B∩O", Keep::Meet, topo::intersect(&b, &o, tol)),
        ("B∖O", Keep::BLessO, topo::subtract(&b, &o, tol)),
    ];
    every_op_meets_once(&ops, &o, &b);
}

/// **The ring's solid is embedded through its section's join**: the
/// union of [`the_ring`]'s operands (the first of
/// [`a_ball_against_a_donut_carries_onto_the_torus_and_builds`]), its one
/// solid asked as the at-rest gate asks it (`clearance::embedded`, depth
/// 40, 65,536 pairs). Its torus and sphere share a closed spline section
/// with one vertex; the cells holding that join are presented across it
/// and parted by the section's graph, each read on across its own join.
/// Red, `Uncertified` at the section edge on the departure arm, where the
/// presentation or the graph reads the closed spline only up to its
/// span's end.
#[test]
fn the_rings_solid_is_embedded_through_its_sections_join() {
    let tol = Tol::witness();
    let (ball0, ring) = the_ring();
    let built = topo::union(&ball0, &ring, tol).expect("the ring builds");
    let at = &built.body().expect("a body").body;
    let g = at.geometric();
    let band = geom_core::Band::linear(tol).expect("the run's band");
    let budgets = topo::clearance::Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
    };
    for (solid, _) in at.solids() {
        let faces = at.faces_of_solid(solid).expect("its faces");
        let verdict = topo::clearance::embedded(&g, faces, band, budgets).verdict;
        assert!(
            matches!(verdict, topo::clearance::Embedding::Embedded),
            "the ring's solid {solid:?}: {verdict:?}"
        );
    }
}

/// The pair of a `kinds[0]` and a `kinds[1]` face of `a ∪ b` that share
/// `halves` of a section loop cut in two, the `nth` such pair, asked by
/// themselves as the at-rest gate asks a solid (depth 40, 65,536 pairs), is
/// embedded.
fn a_loop_cut_in_two_is_embedded(
    a: &AtRestBody<f64>,
    b: &AtRestBody<f64>,
    kinds: [SurfaceKind; 2],
    halves: usize,
    nth: usize,
) {
    let tol = Tol::witness();
    let built = topo::union(a, b, tol).expect("the union builds");
    let at = &built.body().expect("a body").body;
    let g = at.geometric();
    let band = geom_core::Band::linear(tol).expect("the run's band");
    let budgets = topo::clearance::Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
        max_decisions: topo::clearance::DEFAULT_MAX_DECISIONS,
    };
    let faces: Vec<_> = at.faces().map(|(f, _)| f).collect();
    let of = |f, kind| topo::query::face_surface_kind(at, f) == Some(kind);
    let pairs: Vec<_> = faces
        .iter()
        .flat_map(|&a| faces.iter().map(move |&b| (a, b)))
        .filter(|&(a, b)| of(a, kinds[0]) && of(b, kinds[1]))
        .filter(|&(a, b)| kinds[0] != kinds[1] || a < b)
        .filter(|&(a, b)| topo::query::edges_between(at, a, b).is_some_and(|e| e.len() == halves))
        .collect();
    let &(x, y) = pairs.get(nth).expect("a section loop cut in two");
    let verdict = topo::clearance::embedded(&g, vec![x, y], band, budgets).verdict;
    assert!(
        matches!(verdict, topo::clearance::Embedding::Embedded),
        "{x:?}, {y:?} of {pairs:?}: {verdict:?}"
    );
}

/// **A sphere and a torus that share their section's two halves are
/// embedded**: of [`a_ball_against_a_donut_carries_onto_the_torus_and_builds`]'s
/// ball ∪ donut about `(1, 1, 0)`, the sphere face and the torus face either
/// side of one section loop. The loop is cut at two vertices, where it
/// crosses the sphere's seam and the torus's. At each the two halves, both
/// shared, meet at a straight angle, which each chart reads as one run
/// through the vertex. The two faces are pieces of a ball's and a donut's
/// surfaces, which meet nowhere but on their section, and each lies wholly
/// on its own side of it. Red, `Uncertified` at the section edge before any
/// split, where either chart reads no such run.
#[test]
fn a_sphere_and_a_torus_sharing_two_halves_of_their_section_are_embedded() {
    let about = placed(
        &donut(),
        Vec3::new(1.0, 1.0, 0.0),
        0.9,
        Vec3::new(0.05, 0.1, 0.02),
    );
    let ball0 = placed(&ball(), Vec3::unit_x(), 0.0, Vec3::new(0.0, 0.0, 0.0));
    // Either section loop's pair would do: the second is the cheaper.
    let kinds = [SurfaceKind::Sphere, SurfaceKind::Torus];
    a_loop_cut_in_two_is_embedded(&ball0, &about, kinds, 2, 1);
}

/// **A sphere and a cylinder that share their section's two halves are
/// embedded**: the ball and a rod of radius 0.2 revolved about `y`, turned
/// 0.7 about `z` and moved 0.1 in `x`. The rod's wall is one face with one
/// seam, so a section loop is cut where it crosses that seam and the
/// sphere's, and the pair shares two spline halves; an extruded rod's wall
/// is two faces, each sharing one. The cylinder reads the two as one run
/// though neither is a conic. Red, `Uncertified` at the section edge before
/// any split, where either chart reads no such run.
#[test]
fn a_sphere_and_a_revolved_rod_sharing_two_halves_of_their_section_are_embedded() {
    let outline = bulge_loop(
        [(0.0, -1.0), (0.2, -1.0), (0.2, 1.0), (0.0, 1.0)]
            .map(|(x, y)| (Point2::new(x, y), 0.0))
            .to_vec(),
    );
    let rod = revolve(
        &validated(vec![outline]),
        axis_y(),
        Revolution::Full,
        Tol::witness(),
    )
    .unwrap()
    .body
    .into_body();
    let rod = placed(&rod, Vec3::unit_z(), 0.7, Vec3::new(0.1, 0.0, 0.0));
    let ball0 = placed(&ball(), Vec3::unit_x(), 0.0, Vec3::new(0.0, 0.0, 0.0));
    let kinds = [SurfaceKind::Sphere, SurfaceKind::Cylinder];
    a_loop_cut_in_two_is_embedded(&ball0, &rod, kinds, 2, 0);
}

/// **A ball and one half of a wall that share one half of their section are
/// embedded**: a cylinder of radius ½ and a ball of radius 0.7, its centre
/// 0.1 off the axis (`cylinder_sphere_frame`'s pose of two loops). An
/// extruded wall is two faces, so a section loop is cut where it crosses the
/// wall's seams, and each half wall shares one half with the ball's face. At
/// each cut the ball's two halves meet at a straight angle, one shared by
/// the pair and one not, which the ball reads as one run on past the vertex.
///
/// The cuts lie on a line the walk splits the ball's cells at, so the shared
/// half ends on a cell's last column and the other starts a rounding past
/// it. Red, `Uncertified` at the section edge: as stuck together where the
/// ball reads no such run, and at the depth floor where its cell is not
/// widened to the other half's start.
#[test]
fn a_ball_and_a_half_wall_sharing_one_half_of_their_section_are_embedded() {
    let wall = germ_pair::cyl(0.5, 1.0);
    let wall = finished("the cylinder", wall, Tol::witness());
    let ball0 = through_the_wall(0.7, [0.1, 0.0, 0.0]);
    let kinds = [SurfaceKind::Cylinder, SurfaceKind::Sphere];
    a_loop_cut_in_two_is_embedded(&wall, &ball0, kinds, 1, 0);
}

/// **Two half walls that share one half of their section are embedded**: a
/// cylinder of radius 1 and one of radius 0.6 across it at a right angle
/// (`verbs_germarms2`'s unequal radii), cut and read as
/// [`a_ball_and_a_half_wall_sharing_one_half_of_their_section_are_embedded`]'s.
/// Here the run's other half, fitted to the section within the tolerance,
/// misses the image of the cell that ends at the cut. Red, `Uncertified` at
/// the section edge: as stuck together where a wall reads no such run, and at
/// the depth floor where the graph is not read over what the cell holds of
/// the other half.
#[test]
fn two_half_walls_sharing_one_half_of_their_section_are_embedded() {
    let (tol, quarter) = (Tol::witness(), core::f64::consts::FRAC_PI_2);
    let wide = finished("the wide wall", germ_pair::cyl(1.0, 2.0), tol);
    let thin = germ_pair::spin(&germ_pair::cyl(0.6, 2.0), Vec3::unit_x(), quarter);
    let thin = finished("the thin wall", thin, tol);
    let kinds = [SurfaceKind::Cylinder; 2];
    a_loop_cut_in_two_is_embedded(&wide, &thin, kinds, 1, 1);
}

/// The donut ∩ the moved ball, and its torus faces.
fn donut_in_the_moved_ball() -> (Body<f64>, Vec<topo::FaceKey>) {
    let tol = Tol::witness();
    let o = placed(&donut(), Vec3::unit_x(), 0.0, Vec3::new(0.0, 0.0, 0.0));
    let Ok(topo::BooleanResult::Body(met)) = topo::intersect(&o, &moved_ball(), tol) else {
        panic!("donut ∩ ball builds");
    };
    let body = met.body.into_body();
    let tori = body
        .faces()
        .map(|(k, _)| k)
        .filter(|&k| {
            body.face_surface(k)
                .is_ok_and(|s| s.kind() == SurfaceKind::Torus)
        })
        .collect();
    (body, tori)
}

/// The embedding question on `faces` of `body` at this run's ε, and the
/// cells it split.
fn asked(body: &Body<f64>, faces: Vec<topo::FaceKey>) -> (topo::clearance::Embedding, usize) {
    let tol = Tol::witness();
    let band = geom_core::Band::linear(tol).expect("a band");
    let budgets = topo::clearance::Budgets {
        max_cell_pairs: 1 << 16,
        ..topo::clearance::Budgets::MIN_SEPARATION
    };
    let g = topo::geometric(body, tol).expect("the result's body is geometric");
    let read = topo::clearance::embedded(&g, faces, band, budgets);
    (read.verdict, read.receipt.splits)
}

/// **A section's row that ends past the line its vertex is on is read up to
/// it, on the faces of a body** (`topo`'s `clearance::past_line`, through the
/// lift): of the donut ∩ the moved ball, two faces are bounded by a spline
/// that ends on the donut's seam `u = 0` and is stored ending past it, one
/// where the loop enters the spline and one where it leaves it, and a third by
/// splines stored ending past the tube's top and bottom, `v = ±π/2`. Each
/// such bound of the extent is read at the line, every other as stored; and
/// every pair of the body's torus faces is `Embedded`, in under 600 splits
/// together (454 when written; the three pairs alone split 551 to refuse).
/// Red if the lift asks for no row past a line, asks at the row's other end
/// or of another vertex, or if the piece left out is not the shortest: three
/// pairs then split to the depth floor and refuse.
#[test]
fn a_spline_ending_past_the_seam_is_read_up_to_it_and_its_pairs_are_embedded() {
    // Pinned red at 1e-6, as it has been since PR 10207 landed it: a bound
    // read up to a line moves by under a flat 1e-11, whatever the run's ε,
    // and at 1e-6 one torus face's u starts 7.7e-10 before the seam and is
    // read from 0. Since BORDERS' PR 10527 it stops on the same face's
    // other bound instead, read 2.8e-10 off, again past the flat slack
    // (`work/embedgate/the-spline-past-the-seam-rows-flat-slack-is-red-at-1e-6.md`).
    test_utils::pinned_red::row(
        Tol::witness().eps(),
        &[1e-6],
        "a spline ending past the seam",
        &[
            "FaceKey(2v3): [(-1.5327708190452132, 0.29227184707957043), (-1.570796328",
            "read [(-1.5327708190452132, 0.29227184707957043), (-1.570796328",
        ],
        a_spline_ending_past_the_seam_is_read_up_to_it_and_its_pairs_are_embedded_row,
    );
}

/// The row
/// [`a_spline_ending_past_the_seam_is_read_up_to_it_and_its_pairs_are_embedded`]
/// runs, under its pin.
fn a_spline_ending_past_the_seam_is_read_up_to_it_and_its_pairs_are_embedded_row() {
    if Tol::witness().eps() == test_utils::least_eps() {
        test_utils::vacuity::stood_down(
            "a spline ending past the seam at the least ε",
            "that the extents are read up to the seam and the tube's top and bottom, and that the \
             torus faces' pairs are embedded: the donut ∩ the ball, which the \
             row builds, ran past 20 minutes near that ε \
             (`work/lathe/the-ball-donut-spline-placements-ops-run-for-many-minutes-at-1e-12.md`)",
        );
        return;
    }
    let (body, tori) = donut_in_the_moved_ball();
    let band = geom_core::Band::linear(Tol::witness()).expect("a band");
    let lines = [
        0.0,
        core::f64::consts::FRAC_PI_2,
        -core::f64::consts::FRAC_PI_2,
    ];
    let mut past = [0, 0];
    for &face in &tori {
        let [stored, read] =
            topo::test_support::chart_extents(&body, face, band).expect("an extent");
        for k in 0..2 {
            for (was, now) in [(stored[k].0, read[k].0), (read[k].1, stored[k].1)] {
                // Read inward of the stored bound, at the line, or as stored.
                if was < now {
                    let line = if was == stored[k].0 { now } else { was };
                    assert!(lines.contains(&line), "{face:?}: {stored:?} read {read:?}");
                    assert!(now - was < 1e-11, "{face:?}: {stored:?} read {read:?}");
                    past[k] += 1;
                }
                assert!(was <= now, "{face:?}: {stored:?} read {read:?}");
            }
        }
    }
    assert_eq!(past, [2, 2], "bounds read at a line, on u and on v");
    let mut splits = 0;
    for (i, &a) in tori.iter().enumerate() {
        for &b in &tori[i + 1..] {
            let (verdict, n) = asked(&body, vec![a, b]);
            assert!(
                matches!(verdict, topo::clearance::Embedding::Embedded),
                "{a:?}, {b:?}: {verdict:?}"
            );
            splits += n;
        }
    }
    assert!(splits < 600, "{splits} splits");
}

/// **The donut ∩ the moved ball is `Embedded` whole**, its three pairs across
/// the seam among its faces
/// ([`a_spline_ending_past_the_seam_is_read_up_to_it_and_its_pairs_are_embedded`]).
#[test]
fn the_donut_in_the_moved_ball_is_embedded_whole() {
    if Tol::witness().eps() == test_utils::least_eps() {
        test_utils::vacuity::stood_down(
            "the donut in the moved ball at the least ε",
            "that the body's seven faces are embedded together: the donut ∩ the ball, which the \
             row builds, ran past 20 minutes near that ε \
             (`work/lathe/the-ball-donut-spline-placements-ops-run-for-many-minutes-at-1e-12.md`)",
        );
        return;
    }
    let (body, _) = donut_in_the_moved_ball();
    let faces: Vec<_> = body.faces().map(|(k, _)| k).collect();
    assert_eq!(faces.len(), 7);
    let (verdict, _) = asked(&body, faces);
    assert!(
        matches!(verdict, topo::clearance::Embedding::Embedded),
        "{verdict:?}"
    );
}
