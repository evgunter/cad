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

use crate::revolve_common::{axis_y, validated};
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

/// **A ball against a donut at four placements builds**: each union's
/// chorded sphere faces and its torus faces measure through the
/// rotational lane, the torus ring's face and the faces of a ring's run
/// alike. No body here is held to a volume of its own
/// (`work/spiricarm/the-general-pose-torus-germ-unions-that-build-have-no-volume-truth.md`).
#[test]
fn a_ball_against_a_donut_carries_onto_the_torus_and_builds() {
    let tol = Tol::witness();
    let origin = Vec3::new(0.0, 0.0, 0.0);
    let (ball0, donut0) = (
        placed(&ball(), Vec3::unit_x(), 0.0, origin),
        placed(&donut(), Vec3::unit_x(), 0.0, origin),
    );
    let ring = placed(&donut(), Vec3::unit_x(), 0.7, Vec3::new(0.1, 0.35, 0.2));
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
/// [`the_spline_edge_placement_under_every_op_at_1e_12`] holds the six
/// ops, `#[ignore]`d: the nightly's full-suite coverage
/// (`scripts/full-suite-coverage.py`) requires every listed row reported
/// at every ε, so an `-E` exclusion of this row at 1e-12 would leave it
/// unreported there.
#[test]
fn the_spline_edge_placement_under_every_op() {
    if Tol::witness().eps() == 1e-12 {
        // The operands only: the ops are the ignored sibling's.
        let o = placed(&donut(), Vec3::unit_x(), 0.0, Vec3::new(0.0, 0.0, 0.0));
        operands_at_their_closed_forms(&o, &moved_ball());
        return;
    }
    every_op();
}

/// **[`the_spline_edge_placement_under_every_op`] at ε 1e-12**, ignored:
/// the donut-first ∪ and ∖ build in 943 s and 774 s (release), the ∩ runs
/// past 1200 s, and the ball-first three run past 300 s each, on main as
/// here
/// (`work/lathe/the-ball-donut-spline-placements-ops-run-for-many-minutes-at-1e-12.md`).
/// Run it with `CAD_TOLERANCE_EPS=1e-12`.
#[test]
#[ignore = "each op runs 13 to 20+ minutes at ε 1e-12: work/lathe/the-ball-donut-spline-placements-ops-run-for-many-minutes-at-1e-12.md"]
fn the_spline_edge_placement_under_every_op_at_1e_12() {
    assert_eq!(
        Tol::witness().eps(),
        1e-12,
        "this row is its sibling's ε 1e-12 reading: run it with CAD_TOLERANCE_EPS=1e-12"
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
/// ball against the donut turned `0.7` about `x` and moved to
/// `(0.1, 0.35, 0.2)` (the first union of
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
    let origin = Vec3::new(0.0, 0.0, 0.0);
    let ball0 = placed(&ball(), Vec3::unit_x(), 0.0, origin);
    let ring = placed(&donut(), Vec3::unit_x(), 0.7, Vec3::new(0.1, 0.35, 0.2));
    let built = topo::union(&ball0, &ring, tol).expect("the ring builds");
    let at = &built.body().expect("a body").body;
    let g = at.geometric();
    let band = geom_core::Band::linear(tol).expect("the run's band");
    let budgets = topo::clearance::Budgets {
        max_cell_depth: topo::clearance::DEFAULT_MAX_CELL_DEPTH,
        max_cell_pairs: 65_536,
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

/// REVIEW PROBE (R1, not for merge): the ring's closed non-conic edges,
/// their join's gap and kink, and a dense independent sampling of each.
#[test]
fn review_probe_the_rings_section_join() {
    let tol = Tol::witness();
    let origin = Vec3::new(0.0, 0.0, 0.0);
    let ball0 = placed(&ball(), Vec3::unit_x(), 0.0, origin);
    let ring = placed(&donut(), Vec3::unit_x(), 0.7, Vec3::new(0.1, 0.35, 0.2));
    let built = topo::union(&ball0, &ring, tol).expect("the ring builds");
    let at = &built.body().expect("a body").body;
    let body: &Body<f64> = at;
    let (s, c) = (0.7f64.sin(), 0.7f64.cos());
    // world -> torus local: Rx(-0.7)(p - t)
    let local = |p: Point3<f64>| {
        let (x, y, z) = (p.x - 0.1, p.y - 0.35, p.z - 0.2);
        Point3::new(x, c * y + s * z, -s * y + c * z)
    };
    let turn = |v: Vec3<f64>| Vec3::new(v.x, c * v.y + s * v.z, -s * v.y + c * v.z);
    let mut seen = 0;
    for view in body.edge_views() {
        let key = view.key();
        let Some(curve) = view.certified() else { continue };
        let (v0, v1) = body.edge_vertices(key).expect("a live edge");
        let kind = curve.carrier().kind();
        let (t0, t1) = curve.params();
        println!("EDGE {key:?} kind {kind:?} closed {} span ({t0:?}, {t1:?})", v0 == v1);
        if v0 != v1 || curve.carrier().as_line().is_some() {
            continue;
        }
        let car = curve.carrier();
        let (c0, c1) = (car.eval(t0), car.eval(t1));
        let (d0, d1) = (car.deriv(t0), car.deriv(t1));
        let vp = topo::readback::vertex_point(body, v0).expect("a live vertex");
        let sine = d0.cross(d1).norm() / (d0.norm() * d1.norm());
        println!(
            "  JOIN gap {:e} (vec {:?}) vertex-off start {:e} end {:e} |d0| {:e} |d1| {:e} sine {:e} dot {:e}",
            (c1 - c0).norm(), c1 - c0, (c0 - vp).norm(), (c1 - vp).norm(), d0.norm(), d1.norm(), sine,
            d0.dot(d1) / (d0.norm() * d1.norm())
        );
        println!("  gap along d0 {:e}", (c1 - c0).dot(d0) / d0.norm());
        println!("  certificate {:?}", curve.certificate());
        if format!("{kind:?}").contains("Circle") || format!("{kind:?}").contains("Ellipse") {
            continue;
        }
        seen += 1;
        const N: usize = 4000;
        let pts: Vec<Point3<f64>> = (0..N)
            .map(|i| car.eval(t0 + (t1 - t0) * (i as f64) / (N as f64)))
            .collect();
        let (mut off_s, mut off_t, mut min_sine) = (0.0f64, 0.0f64, f64::INFINITY);
        for &p in &pts {
            let r = (p - Point3::new(0.0, 0.0, 0.0)).norm();
            off_s = off_s.max((r - 0.5).abs());
            let q = local(p);
            let rho = (q.x * q.x + q.z * q.z).sqrt();
            let d = ((rho - 0.6).powi(2) + q.y * q.y).sqrt();
            off_t = off_t.max((d - 0.2).abs());
            let nt = Vec3::new((rho - 0.6) * q.x / rho, q.y, (rho - 0.6) * q.z / rho);
            let ns = turn(p - Point3::new(0.0, 0.0, 0.0));
            let sn = nt.cross(ns).norm() / (nt.norm() * ns.norm());
            min_sine = min_sine.min(sn);
        }
        // Self-distance: samples at least N/40 apart cyclically.
        let mut min_self = f64::INFINITY;
        let mut step_max = 0.0f64;
        for i in 0..N {
            step_max = step_max.max((pts[(i + 1) % N] - pts[i]).norm());
            for j in (i + 1)..N {
                let gap = (j - i).min(N - (j - i));
                if gap < N / 40 {
                    continue;
                }
                min_self = min_self.min((pts[j] - pts[i]).norm());
            }
        }
        println!(
            "  SAMPLED off-sphere {off_s:e} off-torus {off_t:e} min normal sine {min_sine:e} min self-distance {min_self:e} max step {step_max:e}"
        );
    }
    println!("closed non-conic edges sampled: {seen}; faces {}", body.faces().count());
}
