//! R2 review probes for VERBS-SHELLFIX PR-2b (#1180). Print-first,
//! assert where the answer is already known. Lane-private.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic, dead_code)]

use core::f64::consts::PI;

use crate::common::approx::band;
use crate::common::bulge;
use crate::common::oracles::{
    bitten_cone, frustum_wedge_cavity, frustum_wedge_cavity_area, volume_slack,
};
use geom::Surface;
use geom_core::{Point2, Tol, Vec2};
use profile::{Profile, ProfileLoop, SketchPlane, test_support::bulge_loop};
use sweep::test_support::finished;
use sweep::{Revolution, RevolveAxis, revolve};
use topo::Body;

const T: f64 = 1.0 / 128.0;

fn revolved(lp: ProfileLoop<f64>, turn: Revolution<f64>) -> Body<f64> {
    let profile = Profile::new(SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("the meridian validates");
    revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        turn,
        Tol::witness(),
    )
    .expect("the meridian revolves")
    .body
    .into_body()
}

fn frustum(r0: f64, r1: f64, h: f64) -> Body<f64> {
    revolved(
        bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(r0, 0.0), 0.0),
            (Point2::new(r1, h), 0.0),
            (Point2::new(0.0, h), 0.0),
        ]),
        Revolution::Full,
    )
}

fn frustum_volume(r0: f64, r1: f64, h: f64) -> f64 {
    PI * h * (r0 * r0 + r0 * r1 + r1 * r1) / 3.0
}

/// The wall's closed form for a frustum hollowed by `T`: the cavity's
/// cone is the operand's offset perpendicular by the wall.
fn frustum_wall(r0: f64, r1: f64, h: f64) -> f64 {
    let tan_a = (r0 - r1).abs() / h;
    let alpha = tan_a.atan();
    // Distance from the axis at each moved cap station, on the inward
    // offset cone: measure the operand's radius at that station and
    // pull in by t / cos alpha.
    let at = |y: f64| r0 + (r1 - r0) * y / h;
    let c0 = at(T) - T / alpha.cos();
    let c1 = at(h - T) - T / alpha.cos();
    frustum_volume(r0, r1, h) - frustum_volume(c0, c1, h - 2.0 * T)
}

fn cone_faces(body: &Body<f64>) -> Vec<topo::FaceKey> {
    body.faces()
        .filter(|(fk, _)| matches!(body.face_surface(*fk), Ok(Surface::Cone(_))))
        .map(|(k, _)| k)
        .collect()
}

fn describe_cones(what: &str, body: &Body<f64>) {
    for (k, f) in body.faces() {
        if let Ok(Surface::Cone(cone)) = body.face_surface(k) {
            let slope = cone.slope();
            let (apex, axis) = (cone.apex(), cone.axis());
            // Which nappe: the sum of the face's own corner stations.
            println!(
                "[r2] {what}: {k:?} sense={} apex={:?} axis={:?} alpha={slope:?}",
                f.sense.same_sense(),
                apex,
                axis
            );
        }
    }
}

/// **BOTH cone nappes, through `shell`.** `sf2b_axial.rs` pins ONE
/// orientation (a frustum NARROWING upward, whose wall sits below its
/// apex). This row adds the mirror: a frustum WIDENING upward, whose
/// wall sits above its apex. If the nappe turn were resolved the other
/// way round, exactly one of these two would be wrong and the shipped
/// acceptance row would not notice.
#[test]
fn r2_both_cone_nappes_hollow_to_their_closed_forms() {
    let tol = Tol::witness();
    let h = 8.0 / 64.0;
    for (what, r0, r1) in [
        (
            "narrowing upward (wall BELOW its apex)",
            4.0 / 64.0,
            2.0 / 64.0,
        ),
        (
            "widening upward (wall ABOVE its apex)",
            2.0 / 64.0,
            4.0 / 64.0,
        ),
    ] {
        let body = topo::test_support::finished("body", frustum(r0, r1, h), tol);
        describe_cones(what, &body);
        let v_out = topo::test_support::pinned_volume("props", &body, tol).volume;
        match topo::shell(
            &finished("the operand", topo::Body::clone(&body.clone()), tol),
            T,
            tol,
            geom_core::WorkAllowance::ONE,
        ) {
            Ok(topo::Shelled { body: hollow, .. }) => {
                assert_eq!(
                    topo::validate_geometric(&hollow, tol),
                    Ok(()),
                    "{what}: tier 3"
                );
                let v = topo::test_support::pinned_volume("props", &hollow, tol).volume;
                let want = frustum_wall(r0, r1, h);
                println!(
                    "[r2] {what}: operand {v_out}, wall {v} want {want} delta {}",
                    v - want
                );
                assert!(
                    v < v_out,
                    "{what}: a WALL cannot exceed the operand it was cut from ({v} vs {v_out})"
                );
                assert!(
                    (v - want).abs() <= 1e-12,
                    "{what}: the wall's closed form is {want}, got {v}"
                );
            }
            Err(e) => panic!(
                "[r2] {what}: both nappes hollow through `shell`; got {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }
}

/// **The per-chart door on both cone nappes at the wall thickness.**
/// Both doors read one nappe (`topo::group_nappe`), and at `|d| = t`
/// the per-chart door builds on both nappes and both signs: each rim is
/// the moved cone's section with its unmoved cap, and each corner the
/// root of the cap along the band seam meeting it, so the caps no
/// longer stand in front of the cone chart.
#[test]
fn r2_per_chart_door_on_a_mirror_nappe_cone() {
    let tol = Tol::witness();
    let h = 8.0 / 64.0;
    for (what, r0, r1) in [
        ("narrowing upward", 4.0 / 64.0, 2.0 / 64.0),
        ("widening upward", 2.0 / 64.0, 4.0 / 64.0),
    ] {
        let body = frustum(r0, r1, h);
        let faces = cone_faces(&body);
        for signed in [-T, T] {
            let mut work = body.clone();
            let got = topo::replace_faces_offset(
                &mut work,
                &faces,
                signed,
                tol,
                geom_core::WorkAllowance::ONE,
            );
            // The caps no longer stand in front of the cone chart: each
            // rim is the moved cone's section with its cap.
            if let Err(e) = got {
                panic!(
                    "[r2] per-chart {what} d={signed}: REFUSED {e_at}",
                    e_at = e.render(geom_brep::recourse::Reading::Build)
                );
            }
        }
    }
}

/// **A CONICAL wedge hollows, its meridian edges resting as exact
/// hyperbolic arcs.** A cavity moves the wedge's meridian caps off the
/// axis, and a plane parallel to a cone's axis beside its apex cuts it
/// in a hyperbola: each moved wall/cap edge is the moved pair's
/// rational-quadratic arc between the moved corners, and it rests
/// because the plane×cone section states the crossing angle's floor and
/// the tube's clearance (C2). At a quarter turn and a third of a turn
/// the hollow passes tier 3, carries the two hyperbolic arcs, and
/// measures the operand less the cavity's closed form
/// ([`frustum_wedge_cavity`]). At a 1/12 turn the moved caps' crossing
/// line, `T/sin 15°` from the axis, leaves the shrunk top disc (radius
/// `R(h − T) ≈ 0.025`): the cavity is not the operand's shape, and the
/// door refuses the edge that would run backwards.
#[test]
fn r2_a_conical_wedge_hollows_with_hyperbolic_meridian_edges() {
    let tol = Tol::witness();
    let (r0, r1, h) = (4.0 / 64.0, 2.0 / 64.0, 8.0 / 64.0);
    let wedge = |turn: f64| {
        let meridian = vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(r0, 0.0), 0.0),
            (Point2::new(r1, h), 0.0),
            (Point2::new(0.0, h), 0.0),
        ];
        topo::test_support::finished(
            "body",
            revolved(bulge_loop(meridian), Revolution::Partial(turn)),
            tol,
        )
    };
    for (what, turn) in [
        ("a quarter turn", PI / 2.0),
        ("a third of a turn", 2.0 * PI / 3.0),
    ] {
        let body = wedge(turn);
        let topo::Shelled { body: hollow, .. } = topo::shell(
            &finished("the operand", topo::Body::clone(&body.clone()), tol),
            T,
            tol,
            geom_core::WorkAllowance::ONE,
        )
        .unwrap_or_else(|e| {
            panic!(
                "conical wedge {what}: the hollow builds, got {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            )
        });
        assert_eq!(
            topo::validate_geometric(&hollow, tol),
            Ok(()),
            "conical wedge {what}: tier 3"
        );
        // The cavity's caps are bounded by the hyperbolic arcs, rational
        // quadratics: each face's window is read off its edges' covers,
        // so every face of the hollow has one.
        let side = topo::clearance::Side {
            body: &hollow,
            faces: hollow.faces().map(|(k, _)| k).collect(),
        };
        if let Err(e) = side.windows(
            topo::clearance::Which::First,
            geom_core::Band::linear(geom_core::Tol::witness()).unwrap(),
        ) {
            panic!("conical wedge {what}: every face has a window, got {e:?}");
        }
        let arcs = hollow
            .edges()
            .filter(|(_, edge)| {
                matches!(
                    hollow.get_curve_geom(edge.curve),
                    Some(topo::CurveGeom::Certified(c))
                        if matches!(c.carrier(), geom::Curve3::Nurbs(_))
                )
            })
            .count();
        assert_eq!(
            arcs, 2,
            "conical wedge {what}: the two moved meridian edges are arcs"
        );
        let measured = topo::test_support::pinned_volume("props", &hollow, tol);
        let want = turn / (2.0 * PI) * frustum_volume(r0, r1, h)
            - frustum_wedge_cavity(r0, r1, h, turn, T);
        println!(
            "[r2] conical wedge {what}: wall {} want {want} delta {:e}",
            measured.volume,
            measured.volume - want
        );
        assert!(
            (measured.volume - want).abs() <= volume_slack(&measured, want),
            "conical wedge {what}: the wall's closed form is {want}, got {}",
            measured.volume
        );
        // The area: the operand's boundary and the cavity's, whose cone
        // face and moved caps are bounded by the hyperbolic arcs (the
        // cone cap through the certified rim lane about its apex).
        let area = frustum_wedge_cavity_area(r0, r1, h, turn, 0.0)
            + frustum_wedge_cavity_area(r0, r1, h, turn, T);
        println!(
            "[r2] conical wedge {what}: area {} want {area} delta {:e} pad {:e}",
            measured.surface_area,
            measured.surface_area - area,
            measured.area_pad
        );
        assert!(
            (measured.surface_area - area).abs() <= measured.area_pad + 1e-12 * area,
            "conical wedge {what}: the boundary's closed form is {area}, got {}",
            measured.surface_area
        );
    }
    let err = topo::shell(&wedge(PI / 6.0), T, tol, geom_core::WorkAllowance::ONE)
        .expect_err("the door refuses");
    let topo::ShellError::Face { error, .. } = err else {
        panic!(
            "expected the axial door's refusal, got {err_at}",
            err_at = err.render(geom_brep::recourse::Reading::Build)
        );
    };
    let got = *error;
    assert!(
        matches!(
            got,
            topo::ReplaceFaceError::MovedCornersPass {
                cause: topo::PassCause::UsedUp(_),
                ..
            }
        ),
        "conical wedge a 1/12 turn: an edge whose corners pass, got {got_at}",
        got_at = got.render(geom_brep::recourse::Reading::Build)
    );
}

/// A wedge of the whole cone, `turn` about its axis, its apex in the
/// body at the top or at the bottom, its base `r0` wide and `h` from the
/// apex.
pub(crate) fn whole_cone_wedge(
    (r0, h): (f64, f64),
    turn: f64,
    up: bool,
    tol: Tol,
) -> topo::AtRestBody<f64> {
    let at = |x: f64, z: f64| (Point2::new(x, if up { z } else { h - z }), 0.0);
    let mut meridian = vec![at(0.0, 0.0), at(r0, 0.0), at(0.0, h)];
    if !up {
        meridian.reverse();
    }
    topo::test_support::finished(
        "body",
        revolved(bulge_loop(meridian), Revolution::Partial(turn)),
        tol,
    )
}

/// **A wedge of the whole cone hollows, its apex in the body.** The
/// apex corner stands between the cone and both caps, and moves to where
/// the moved caps' crossing line, `T/sin(turn/2)` from the axis, meets
/// the moved cone on the nappe that the wall stands on. The moved apex is
/// nearer the base than the old one, so that corner's own height does not
/// say which nappe. Run each way up, so that neither nappe is the one a
/// default would answer.
#[test]
fn a_whole_cones_wedge_hollows_at_its_apex_corner() {
    let (r0, h) = (4.0 / 64.0, 8.0 / 64.0);
    for turn in [PI / 2.0, 2.0 * PI / 3.0] {
        for up in [true, false] {
            hollows((r0, h), turn, up, T);
        }
    }
}

/// The wedge's shell at `t`, its volume against the closed form.
fn hollows((r0, h): (f64, f64), turn: f64, up: bool, t: f64) {
    let tol = Tol::witness();
    let what = format!(
        "r {r0}, h {h}, turn {turn}, wall {t}, apex {}",
        if up { "up" } else { "down" }
    );
    let body = whole_cone_wedge((r0, h), turn, up, tol);
    let topo::Shelled { body: hollow, .. } =
        topo::shell(&body, t, tol, geom_core::WorkAllowance::ONE).unwrap_or_else(|e| {
            panic!("{what}: {}", e.render(geom_brep::recourse::Reading::Build))
        });
    let want =
        turn / (2.0 * PI) * frustum_volume(r0, 0.0, h) - frustum_wedge_cavity(r0, 0.0, h, turn, t);
    crate::common::oracles::weighs(&what, &hollow, want);
}

/// **A needle's wedge hollows.** Each hyperbolic arc runs `h` long about a
/// vertex it turns round within the wall's thickness of the axis, so its
/// speed at the base is many times its speed at the corner.
#[test]
fn a_needles_wedge_hollows() {
    for up in [true, false] {
        hollows((0.2, 1.0), PI / 2.0, up, 0.02);
    }
}

/// **An arc's pieces are read at the speed of their own stretch.** A reflex
/// wedge of a wide cone, whose arcs come down on the corner slantwise. Read at
/// the whole arc's speed, the pieces beside the corner reach past it by more
/// than the crossing gate allows a shared corner.
#[test]
fn a_wide_reflex_wedge_of_the_whole_cone_hollows() {
    for up in [true, false] {
        hollows((1.0, 1.0), 1.5 * PI, up, 0.03);
        for wall in [0.03, 0.05] {
            hollows((1.0, 1.0), 11.0 / 6.0 * PI, up, wall);
        }
    }
}

/// **A slim cone's reflex wedge hollows.** Its moved caps cross behind the
/// axis, and each hyperbolic arc runs over its vertex and comes down on the
/// corner at the tip nearly along the caps' crossing line. So it stays within
/// the band of that line for many bands past the corner, and no width that a
/// shared corner is given holds it. What the crossing gate asks is whether
/// the arc meets the line again.
#[test]
fn a_slim_cones_reflex_wedge_hollows() {
    for (cone, wall) in [((0.2, 1.0), 0.012), ((4.0 / 64.0, 8.0 / 64.0), T)] {
        for turn in [1.5 * PI, 11.0 / 6.0 * PI] {
            for up in [true, false] {
                hollows(cone, turn, up, wall);
            }
        }
    }
}

/// **A slim cone with a quarter bitten out past its axis hollows**, at walls
/// from a fifth of a millimetre to sixteen. Its two flat walls meet in a
/// re-entrant edge, and its tip is gone with the bite. Where the edge comes
/// out of the cone, each flat's arc comes to the corner nearly along it.
#[test]
fn a_bitten_slim_cone_hollows_at_every_wall() {
    let tol = Tol::witness();
    let ((r0, h), (a, b)) = ((0.2, 1.0), (0.02, 0.03));
    let cone = finished(
        "the cone",
        revolved(
            bulge_loop(vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(r0, 0.0), 0.0),
                (Point2::new(0.0, h), 0.0),
            ]),
            Revolution::Full,
        ),
        tol,
    );
    let bite = finished(
        "the bite",
        sweep::test_support::brick::<f64>((-a, 0.6), (-1.0, 2.0), (-b, 0.6), tol),
        tol,
    );
    let Ok(topo::BooleanResult::Body(bitten)) = topo::subtract(&cone, &bite, tol) else {
        panic!("the bite leaves a body")
    };
    for t in [0.0002, 0.001, 0.004, 0.012, 0.016] {
        let topo::Shelled { body: hollow, .. } =
            topo::shell(&bitten.body, t, tol, geom_core::WorkAllowance::ONE).unwrap_or_else(|e| {
                panic!(
                    "wall {t}: {}",
                    e.render(geom_brep::recourse::Reading::Build)
                )
            });
        let want = bitten_cone(r0, h, (a, b), 0.0) - bitten_cone(r0, h, (a, b), t);
        crate::common::oracles::weighs(&format!("bitten, wall {t}"), &hollow, want);
    }
}

/// **A step cut in a cone's side and a pocket in its base cross at one wall
/// and not just under it.** The two share no face, so the crossing gate alone
/// holds them apart. The step's flats end in the cone's conics, a hyperbola
/// on the steep one, and meet in a root that the moves carry down onto the
/// pocket's rising floor. That happens at the wall `t` where the root, which
/// goes down `drop·t`, and the floor, which comes up `t`, have closed the gap
/// between them.
#[test]
fn a_step_cut_and_a_pocket_hollow_until_their_walls_cross() {
    let tol = Tol::witness();
    let (r, h) = (1.3, 1.5);
    let ((x0, y0), (rise, lean)) = ((0.13, 0.52), (0.34, 0.24));
    let (a, floor, b) = (0.4, 0.41, 0.12);
    let (k, flat, steep) = (r / h, 1.0_f64.hypot(rise), 1.0_f64.hypot(lean));
    let point = |x: f64, y: f64| (Point2::new(x, y), 0.0);
    let cone = finished(
        "the cone",
        revolved(
            bulge_loop(vec![point(0.0, 0.0), point(r, 0.0), point(0.0, h)]),
            Revolution::Full,
        ),
        tol,
    );
    let step = finished(
        "the step",
        sweep::test_support::prism_at(
            vec![
                point(x0, y0),
                point(x0 + 4.0, y0 + 4.0 * rise),
                point(x0 - 4.0 * lean, y0 + 4.0),
            ],
            -2.0,
            4.0,
            tol,
        ),
        tol,
    );
    let pocket = finished(
        "the pocket",
        sweep::test_support::brick::<f64>((-a, a), (-1.0, floor), (-b, b), tol),
        tol,
    );
    let less = |from: &topo::AtRestBody<f64>, tool: &topo::AtRestBody<f64>| {
        let Ok(topo::BooleanResult::Body(left)) = topo::subtract(from, tool, tol) else {
            panic!("a body is left")
        };
        left.body
    };
    let body = less(&less(&cone, &step), &pocket);

    // The volume at least `t` deep, by its sections: the disc of radius
    // `R(y)`, less the chord-bounded strip of the moved step and the moved
    // pocket's rectangle.
    let drop = (flat + rise * steep) / (1.0 + rise * lean);
    let deep = |t: f64| {
        let radius = |y: f64| r - k * y - t * k.hypot(1.0);
        let segment = |y: f64, x: f64| {
            let radius = radius(y).max(0.0);
            let x = x.clamp(-radius, radius);
            let half = (radius * radius - x * x).max(0.0).sqrt();
            x * half + radius * radius * x.atan2(half)
        };
        let past_steep = |y: f64| x0 - lean * (y - y0) - t * steep;
        let past_flat = |y: f64| x0 + (y - y0 + t * flat) / rise;
        let below = |y: f64| PI * radius(y).powi(2);
        let beside = |y: f64| below(y) - segment(y, past_flat(y)) + segment(y, past_steep(y));
        let root = y0 - drop * t;
        let out = (r - t * k.hypot(1.0) - x0 + (y0 - t * flat) / rise) / (k + rise.recip());
        let top = (x0 + lean * y0 - t * steep + r - t * k.hypot(1.0)) / (k + lean);
        crate::common::oracles::simpson(&below, t, root)
            + crate::common::oracles::simpson(&beside, root, out)
            + crate::common::oracles::simpson(&beside, out, top)
            - 4.0 * (a + t) * (b + t) * floor
    };
    let meet = (y0 - floor) / (1.0 + drop);
    let shell = |t: f64| topo::shell(&body, t, tol, geom_core::WorkAllowance::ONE);
    for wall in [0.5 * meet, 0.999 * meet] {
        let topo::Shelled { body: hollow, .. } = shell(wall).unwrap_or_else(|e| {
            panic!(
                "wall {wall}: {}",
                e.render(geom_brep::recourse::Reading::Build)
            )
        });
        let want = deep(0.0) - deep(wall);
        crate::common::oracles::weighs(&format!("wall {wall}"), &hollow, want);
    }
    for wall in [1.001 * meet, 1.1 * meet] {
        let got = shell(wall).map(|_| "a body");
        assert!(
            matches!(got, Err(topo::ShellError::OffsetsCross { .. })),
            "wall {wall}: {got:?}"
        );
    }
}

/// **The wedge at degenerate turns.** The azimuth solve's two roots are
/// separated by `2 rho sin d`; a wedge whose two meridian caps are
/// nearly parallel (a half turn) or very sharp should refuse rather
/// than build. Print-first: a hollow is checked against the closed form
/// where the geometry has one.
#[test]
fn r2_wedge_at_degenerate_turns() {
    let tol = Tol::witness();
    let (r, h) = (3.0 / 64.0, 8.0 / 64.0);
    let two_chord = |rr: f64, d: f64| {
        let top = (rr * rr - d * d).sqrt();
        let f = |x: f64| x * (rr * rr - x * x).sqrt() / 2.0 + rr * rr * (x / rr).asin() / 2.0;
        f(top) - f(d) - d * (top - d)
    };
    for (what, turn) in [
        ("a 1/64 turn", PI / 32.0),
        ("a 1/12 turn", PI / 6.0),
        ("a quarter turn", PI / 2.0),
        ("a HALF turn (coplanar caps)", PI),
        ("a 3/4 turn (reflex)", 3.0 * PI / 2.0),
    ] {
        let body = topo::test_support::finished(
            "body",
            revolved(
                bulge_loop(vec![
                    (Point2::new(0.0, 0.0), 0.0),
                    (Point2::new(r, 0.0), 0.0),
                    (Point2::new(r, h), 0.0),
                    (Point2::new(0.0, h), 0.0),
                ]),
                Revolution::Partial(turn),
            ),
            tol,
        );
        let v0 = topo::test_support::pinned_volume("props", &body, tol).volume;
        match topo::shell(
            &finished("the operand", topo::Body::clone(&body.clone()), tol),
            T,
            tol,
            geom_core::WorkAllowance::ONE,
        ) {
            Ok(topo::Shelled { body: hollow, .. }) => {
                let v = topo::test_support::pinned_volume("props", &hollow, tol).volume;
                let valid = topo::validate_geometric(&hollow, tol);
                println!(
                    "[r2] wedge {what}: operand {v0}, wall {v}, tier3 {:?}, shells {}",
                    valid.is_ok(),
                    hollow.shells().count()
                );
                assert!(v < v0, "wedge {what}: a wall cannot exceed its operand");
                assert!(valid.is_ok(), "wedge {what}: tier 3");
                if (turn - PI / 2.0).abs() < 1e-12 {
                    let want = PI * r * r * h / 4.0 - two_chord(r - T, T) * (h - 2.0 * T);
                    assert!((v - want).abs() <= 1e-15, "quarter turn: {want} vs {v}");
                }
            }
            Err(e) => println!(
                "[r2] wedge {what}: REFUSED {e_at}",
                e_at = e.render(geom_brep::recourse::Reading::Build)
            ),
        }
    }
}

/// **The carried azimuth, checked against the moved chart's own seam.**
/// The door pins a full revolve's rim vertex by carrying `e_old`. That
/// is only right if the MOVED chart's seam still stands at that
/// azimuth. Measured: every moved vertex's azimuth against its
/// operand's, on the bellied pot (plane/cylinder/sphere in one body).
#[test]
fn r2_the_carried_azimuth_survives_both_surfaces_moving() {
    let tol = Tol::witness();
    let (r_foot, y_foot, r_neck, y_mouth, y_c, r_belly) = (
        4.0 / 64.0,
        1.0 / 64.0,
        3.0 / 64.0,
        8.0 / 64.0,
        4.0 / 64.0,
        5.0 / 64.0,
    );
    let c = Point2::new(0.0, y_c);
    let (foot, mouth) = (Point2::new(r_foot, y_foot), Point2::new(r_neck, y_mouth));
    let pot = revolved(
        bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(r_foot, 0.0), 0.0),
            (foot, bulge(foot, mouth, c)),
            (mouth, 0.0),
            (Point2::new(0.0, y_mouth), 0.0),
        ]),
        Revolution::Full,
    );
    println!(
        "[r2] pot residual foot {}",
        r_foot * r_foot + (y_foot - y_c) * (y_foot - y_c) - r_belly * r_belly
    );
    let before: Vec<f64> = pot
        .vertex_points()
        .map(|(_, p)| p)
        .map(|p| p.z.atan2(p.x))
        .collect();
    let hollow = topo::shell(
        &finished("the operand", pot.clone(), tol),
        T,
        tol,
        geom_core::WorkAllowance::ONE,
    )
    .expect("the bellied pot hollows")
    .body;
    let after: Vec<f64> = hollow
        .vertex_points()
        .map(|(_, p)| p)
        .filter(|p| (p.x * p.x + p.z * p.z).sqrt() > 1e-12)
        .map(|p| p.z.atan2(p.x))
        .collect();
    println!("[r2] azimuths before {before:?}");
    println!("[r2] azimuths after  {after:?}");
    for a in &after {
        assert!(
            a.abs() < 1e-15 || (a.abs() - PI).abs() < 1e-15,
            "a moved rim vertex left its seam meridian: {a}"
        );
    }
    // The mouth opens, and the cup's plug is a zone slab.
    let mouth: Vec<topo::FaceKey> = pot
        .faces()
        .filter(|(fk, _)| {
            matches!(pot.face_surface(*fk),
                Ok(Surface::Plane { frame, .. }) if (frame.origin().y - y_mouth).abs() < 1e-15)
        })
        .map(|(k, _)| k)
        .collect();
    match crate::common::shell_flat(
        &finished("the operand", pot.clone(), tol),
        T,
        &mouth,
        tol,
        geom_core::WorkAllowance::ONE,
    ) {
        Ok(topo::Shelled { body: cup, .. }) => {
            let props =
                topo::mass_properties(&cup, tol, topo::test_support::pinned_resolution(tol))
                    .expect("props");
            println!(
                "[r2] the opened cup: V {} shells {} tier3 {:?}",
                props.enclosure.volume,
                cup.shells().count(),
                topo::validate_geometric(&cup, tol).is_ok()
            );
        }
        Err(e) => println!(
            "[r2] the opened cup REFUSED: {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
    }
}

/// **The stepped-meridian vase's OPENED arm** — the branch the shipped
/// `verbs_shell_r2_probes` row still lets return early. Which is it?
#[test]
fn r2_stepped_vase_lift_branch() {
    let tol = Tol::witness();
    let t = 1.0 / 128.0;
    let body = revolved(
        bulge_loop(vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(6.0 / 64.0, 0.0), 0.0),
            (Point2::new(5.0 / 64.0, 4.0 / 64.0), 0.0),
            (Point2::new(3.0 / 64.0, 8.0 / 64.0), 0.0),
            (Point2::new(0.0, 8.0 / 64.0), 0.0),
        ]),
        Revolution::Full,
    );
    match topo::shell(
        &finished("the operand", body.clone(), tol),
        t,
        tol,
        geom_core::WorkAllowance::ONE,
    ) {
        Ok(_) => println!("[r2] stepped vase SEALED: ok"),
        Err(e) => println!(
            "[r2] stepped vase SEALED: REFUSED {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
    }
    let mouth: Vec<topo::FaceKey> = body
        .faces()
        .filter(|(fk, _)| {
            matches!(body.face_surface(*fk),
                Ok(Surface::Plane { frame, .. }) if (frame.origin().y - 8.0 / 64.0).abs() < 1e-15)
        })
        .map(|(k, _)| k)
        .collect();
    match crate::common::shell_flat(
        &finished("the operand", body.clone(), tol),
        t,
        &mouth,
        tol,
        geom_core::WorkAllowance::ONE,
    ) {
        Ok(topo::Shelled { body: cup, .. }) => println!(
            "[r2] stepped vase OPENED: ok, shells {} tier3 {:?}",
            cup.shells().count(),
            topo::validate_geometric(&cup, tol).is_ok()
        ),
        Err(e) => println!(
            "[r2] stepped vase OPENED: REFUSED {e_at}",
            e_at = e.render(geom_brep::recourse::Reading::Build)
        ),
    }
}

/// **Which BRANCH does each fixture take?** `shell` picks the axial
/// door on `topo::is_axial`, and that predicate swallows an escalated
/// margin as `false` — so a body inside the axial class can be routed
/// to the per-chart door without anything saying so. This row prints
/// the branch for every fixture in the corpus, including the ones that
/// refuse.
#[test]
fn r2_which_branch_each_fixture_takes() {
    let (r, h) = (3.0 / 64.0, 8.0 / 64.0);
    let square = |turn| {
        revolved(
            bulge_loop(vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(r, 0.0), 0.0),
                (Point2::new(r, h), 0.0),
                (Point2::new(0.0, h), 0.0),
            ]),
            turn,
        )
    };
    for (what, body) in [
        ("drum (full)", square(Revolution::Full)),
        ("wedge 1/64 turn", square(Revolution::Partial(PI / 32.0))),
        ("wedge 1/12 turn", square(Revolution::Partial(PI / 6.0))),
        ("wedge quarter", square(Revolution::Partial(PI / 2.0))),
        ("wedge half", square(Revolution::Partial(PI))),
        ("frustum narrowing", frustum(4.0 / 64.0, 2.0 / 64.0, h)),
        ("frustum widening", frustum(2.0 / 64.0, 4.0 / 64.0, h)),
    ] {
        println!(
            "[r2] branch {what}: is_axial = {}  ({} faces)",
            // `is_axial` now returns the gate's ESCALATION typed rather
            // than folding it into a `false` (the review's R2-MIN-3), so
            // the printout carries the third outcome as itself.
            match topo::is_axial(&body, band()) {
                Ok(v) => format!("{v}"),
                Err(e) => format!("ESCALATED({e})"),
            },
            body.faces().count()
        );
    }
}
