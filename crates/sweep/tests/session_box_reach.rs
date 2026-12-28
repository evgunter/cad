//! **The session box reads a body's own points**, and it bounds each
//! coordinate (`[tolerance.units]`), so it is a cube: geometry out on its
//! diagonals, farther than 1 km from the origin with every coordinate
//! within it, is in the box. Its carriers' stored extents are asked
//! against the session box scaled by the run's rounding reach over its
//! diagonal once the box holds the body (the rows at the end).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::StoredPoint::Centre;
use geom_core::{Affine3, Point2, Tol, Vec3};
use sweep::Revolution;
use sweep::test_support::{brick, finished, revolved_about_y};

/// **A bar cutting a torus of `R = 700`, `r = 50` inside the box builds**
/// (the full review of PR 6380's probe). The torus about `y`, centred
/// at `(0, 300, 0)`, has every coordinate within 750 m; the bar
/// `[100, 400] × [200, 400] × [400, 800]` within 800 m. Each spiric edge
/// the cut leaves on the torus rides the whole torus as its carrier.
/// Read as coordinates, that carrier's box is the torus operand's own,
/// inside the box, so on the cube this row separates the box's own-points
/// reading only from one that reads the stored terms as a distance from
/// the origin, `|c| + R + r ≈ 1050` m, which refused the cut. No
/// operand in the box can make a carrier's coordinate box leave it.
///
/// At the least ε the torus operand is refused first, by its stored
/// extent ([`bar_cut_torus`]), so this row shows the box's reading only at
/// the other ε.
#[test]
fn a_bar_cutting_a_large_torus_inside_the_box_builds() {
    let tol = Tol::witness();
    let Some(body) = bar_cut_torus(tol) else {
        return;
    };
    assert!(
        topo::validate_geometric(&body, tol).is_ok(),
        "the cut passes the finished-body gate"
    );
}

/// The cut [`a_bar_cutting_a_large_torus_inside_the_box_builds`] makes,
/// unfinished, or `None` at the least ε, where the torus is refused by
/// its stored extent.
fn bar_cut_torus(tol: Tol) -> Option<topo::Body<f64>> {
    let (big_r, r) = (700.0, 50.0);
    let torus = revolved_about_y(
        vec![
            (Point2::new(big_r - r, 0.0), 1.0),
            (Point2::new(big_r + r, 0.0), 1.0),
        ],
        Revolution::Full,
        tol,
    );
    let moved = topo::transform_rigid(
        &torus,
        &geom_core::test_support::rigid(&Affine3::translation(Vec3::new(0.0, 300.0, 0.0)), tol),
    )
    .unwrap();
    // At the least ε the torus's stored extent, its centre 300 m out with
    // its radii 750 m, reaches 1,050 m along `y`, past the session box the
    // door asks it against there: refused, a limit of the kernel, though
    // every point of the torus lies within 750 m.
    if at_least(tol) {
        let refused = topo::validate_geometric(&moved, tol).expect_err("the torus is refused");
        assert!(
            refused.iter().all(|e| matches!(
                e,
                topo::ValidationError::PastRoundingReach { past, .. }
                    if past.what == geom_brep::session_box::Kept::Extent(geom::StoredPoint::Centre)
            )),
            "the torus is refused by its stored extent alone: {refused:?}"
        );
        return None;
    }
    let torus = finished("the torus", moved, tol);
    let bar = finished(
        "the bar",
        brick::<f64>((100.0, 400.0), (200.0, 400.0), (400.0, 800.0), tol),
        tol,
    );
    let cut = topo::intersect(&torus, &bar, tol).expect("the in-box cut");
    Some(
        cut.body()
            .expect("the cut is a body")
            .body
            .clone()
            .into_body(),
    )
}

/// A cylinder of radius `r` about `(cx, cy)`, its circle four quarter
/// arcs (bulge `tan(π/8)`), extruded 1 m: the extrude's own result.
fn quarter_arc_cylinder(
    (cx, cy): (f64, f64),
    r: f64,
) -> Result<topo::Body<f64>, sweep::ExtrudeError> {
    let b = (core::f64::consts::PI / 8.0).tan();
    let lp = profile::test_support::bulge_loop(vec![
        (Point2::new(cx + r, cy), b),
        (Point2::new(cx, cy + r), b),
        (Point2::new(cx - r, cy), b),
        (Point2::new(cx, cy - r), b),
    ]);
    let pf = profile::Profile::new(profile::SketchPlane::xy(), vec![lp])
        .validate(Tol::witness())
        .expect("a valid circle");
    sweep::extrude(
        &pf,
        sweep::Extrusion::straight(1.0, sweep::ExtrudeSide::Along),
        Tol::witness(),
    )
    .map(|built| built.body.into_body())
}

/// **An in-box body of line and arc edges builds out on the box's
/// diagonal.** The session box bounds each coordinate, so it is a cube:
/// a cylinder of radius 400 about `(590, 590)`, its circle four quarter
/// arcs, has every coordinate within 990 m and points 1.23 km from the
/// origin; a brick `[0, 990]² × [0, 1 mm]` has every coordinate within
/// 990 m and its far corner 1.4 km out. Each arc's coordinate range is
/// its cover's, exact, and each line's is at its ends. Both pass the
/// finished-body gate; a cylinder of radius 1001.5 about the origin does
/// not (a radius that the sketch admits at the least ε, where it refuses
/// one past 1,001.9 m). Red against a session box that reads a distance from the origin
/// (a ball), at the vertices or on either edge kind, and against an arc
/// or line arm read 2% looser than exact (990 m reads 1009.8).
#[test]
fn line_and_arc_edges_in_the_box_read_their_exact_reach() {
    let tol = Tol::witness();
    let box_refusal = |e: &dyn std::fmt::Debug| format!("{e:?}").contains("OutsideSessionBox");
    if let Some(near) = test_utils::kernel_limit::pinned(
        quarter_arc_cylinder((590.0, 590.0), 400.0),
        tol.eps(),
        &[],
        "the cylinder out on the diagonal",
    ) {
        assert!(
            topo::validate_geometric(&near, tol).is_ok(),
            "the cylinder of quarter arcs about (590, 590) lies in the box"
        );
    }
    let brick = finished(
        "the brick whose corner is (990, 990)",
        brick::<f64>((0.0, 990.0), (0.0, 990.0), (0.0, 1e-3), tol),
        tol,
    );
    assert!(topo::validate_geometric(&brick, tol).is_ok());
    match quarter_arc_cylinder((0.0, 0.0), 1001.5) {
        Err(e) if box_refusal(&e) => {}
        Err(e)
            if tol.eps() <= test_utils::least_eps()
                && test_utils::kernel_limit::is_kernel_limit(&e) => {}
        other => panic!("the 1001.5 m cylinder is past the box: {other:?}"),
    }
}

/// The session-box refusal `errors` hold, alone: `Some(true)` past the
/// box, `Some(false)` refused as a limit, `None` with no box refusal.
fn box_verdict(errors: &[topo::ValidationError]) -> Option<bool> {
    match errors {
        [topo::ValidationError::OutsideSessionBox { .. }] => Some(true),
        [
            topo::ValidationError::SessionBoxUnshown { .. }
            | topo::ValidationError::SessionBoxUncovered { .. },
        ] => Some(false),
        _ => None,
    }
}

/// How far past the box's farthest face `walls` reach, metres: the
/// largest overshoot among them, NaN where one reads no one number.
fn farthest(walls: &topo::PastWalls) -> f64 {
    walls
        .iter()
        .map(|p| {
            p.margin
                .readable_below_zero()
                .to_string()
                .parse::<f64>()
                .unwrap_or(f64::NAN)
        })
        .fold(f64::NEG_INFINITY, |far, m| {
            if far.is_nan() || m.is_nan() {
                f64::NAN
            } else {
                far.max(m)
            }
        })
}

/// The overshoot of a lone past-the-box refusal past its farthest face,
/// metres.
fn past_margin(errors: &[topo::ValidationError]) -> f64 {
    let [topo::ValidationError::OutsideSessionBox { walls }] = errors else {
        panic!("the past-the-box refusal, alone: {errors:?}");
    };
    let far = farthest(walls);
    assert!(!far.is_nan(), "a margin at f64 reads one number: {walls:?}");
    far
}

/// **A ball past the box is refused as past it however its poles lie**
/// (`work/oneround/the-session-box-reach-misses-a-curved-faces-bulge.md`,
/// the measured example). A ball of `r = 50` centred at `(0, 0, 975)`
/// has its top at `z = 1025`. Poled on `z` that top is a vertex; poled on
/// `y` it is interior to a face, on no vertex or edge, and only the face's
/// inside read (its sphere's `+z` pole, placed on the face) reaches it.
/// Both refuse past the box by 25 m, at the gate and at the door that
/// places the ball there from the origin. The same ball at
/// `(0, 0, 940)`, its top at 990 m, is in the box both ways. *Breaks if*
/// the face read is dropped (poled on `y` is admitted), the inside read
/// is dropped (poled on `y` refuses as a limit) or the cover is read as
/// a point (the ball at 940 m, its ball cover within, still passes, but
/// the loft below refuses past the box).
#[test]
fn a_ball_past_the_box_is_refused_whichever_way_it_is_poled() {
    let tol = Tol::witness();
    for (what, poled) in [
        (
            "poled on y",
            sweep::test_support::ball_poled_y::<f64> as fn(_, _, _) -> _,
        ),
        ("poled on z", sweep::test_support::ball_poled_z),
    ] {
        let far = poled(50.0, Vec3::new(0.0, 0.0, 975.0), tol);
        let errors = topo::validate_geometric(&far, tol).unwrap_err();
        let margin = past_margin(&errors);
        assert!(
            (margin - 25.0).abs() < 1e-6,
            "{what}: 25 m past the box, read {margin}"
        );
        let home = poled(50.0, Vec3::new(0.0, 0.0, 0.0), tol);
        let at = geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, 975.0)).unwrap();
        match topo::session_box_at(&home, &at, tol) {
            Err(topo::MoveError::NotFinished(found)) => {
                let margin = past_margin(found.as_slice());
                assert!((margin - 25.0).abs() < 1e-6, "{what}: placed, {margin}");
            }
            other => panic!("{what}: placed past the box, got {other:?}"),
        }
        let near = poled(50.0, Vec3::new(0.0, 0.0, 940.0), tol);
        assert!(
            topo::validate_geometric(&near, tol).is_ok(),
            "{what}: the ball at 940 m is in the box"
        );
        let in_box = geom_core::RigidMotion::translation(Vec3::new(0.0, 0.0, 940.0)).unwrap();
        assert!(
            topo::session_box_at(&home, &in_box, tol).is_ok(),
            "{what}: placed at 940 m"
        );
    }
}

/// **A torus whose bulge no edge rides is refused past the box**
/// (`work/oneround/the-session-box-reach-misses-a-curved-faces-bulge.md`,
/// the first example). The torus `R = 450`, `r = 400` about `y`, its
/// meridian circle's seams at the top and bottom (`(R, ±r)`), turned a
/// half turn about `y` so its meridian edge faces away from `+x`, and
/// centred at `(250, 0, 0)`: its edges reach 700 m and its outer equator
/// 1100 m, on no edge. Refused past the box by 100 m, at the gate and at
/// the placing door. *Breaks if* the face read or the inside read is
/// dropped (admitted, or a limit).
#[test]
fn a_torus_whose_bulge_no_edge_rides_is_refused_past_the_box() {
    let tol = Tol::witness();
    let (big_r, r) = (450.0, 400.0);
    let torus = revolved_about_y(
        vec![(Point2::new(big_r, -r), 1.0), (Point2::new(big_r, r), 1.0)],
        Revolution::Full,
        tol,
    );
    let turn = geom_core::RigidMotion::rotation(
        geom_core::UnitVec3::new(
            Vec3::new(0.0, 1.0, 0.0),
            geom_core::test_support::StandIn::Reading,
            geom_core::Band::linear(tol).unwrap(),
        )
        .unwrap(),
        core::f64::consts::PI,
    )
    .unwrap();
    let at = geom_core::RigidMotion::translation(Vec3::new(250.0, 0.0, 0.0))
        .unwrap()
        .compose(turn)
        .unwrap();
    let placed = topo::transform_rigid(&torus, &at).unwrap();
    let errors = topo::validate_geometric(&placed, tol).unwrap_err();
    let margin = past_margin(&errors);
    assert!((margin - 100.0).abs() < 1e-6, "100 m past, read {margin}");
    match topo::session_box_at(&torus, &at, tol) {
        Err(topo::MoveError::NotFinished(found)) => {
            let margin = past_margin(found.as_slice());
            assert!((margin - 100.0).abs() < 1e-6, "placed, {margin}");
        }
        other => panic!("placed past the box, got {other:?}"),
    }
}

/// **A body whose cover alone reaches past the box is refused as a
/// limit, not as past it.** The loft prism's `+x` wall is a spline face
/// that flares to `x = 1.375` while its control net, its cover, reaches
/// `x = 1.75`. Moved `998.5` m along `x`, the wall stands at `999.875` m,
/// inside the box, and its cover at `1000.25` m, past it: refused as the
/// limit `SessionBoxUnshown`, at the gate and at the placing door. Moved
/// `998` m, its cover is within and it is admitted. *Breaks if* the limit
/// is refused as past the box, or the cover is read as a point (admitted).
#[test]
fn a_body_whose_cover_alone_is_past_the_box_is_refused_as_a_limit() {
    let tol = Tol::witness();
    let prism = sweep::test_support::loft_prism(tol);
    let at = geom_core::RigidMotion::translation(Vec3::new(998.5, 0.0, 0.0)).unwrap();
    let placed = topo::transform_rigid(&prism, &at).unwrap();
    let errors = topo::validate_geometric(&placed, tol).unwrap_err();
    assert_eq!(box_verdict(&errors), Some(false), "a limit: {errors:?}");
    let [topo::ValidationError::SessionBoxUnshown { walls }] = &errors[..] else {
        panic!("the cover's limit: {errors:?}");
    };
    let said = errors[0].to_string();
    assert!(
        said.contains("not built yet") && said.contains("nearer the origin"),
        "{said}"
    );
    assert!(
        (farthest(walls) - 0.25).abs() < 1e-3,
        "its net reaches 0.25 m past: {said}"
    );
    match topo::session_box_at(&prism, &at, tol) {
        Err(topo::MoveError::NotFinished(found)) => {
            assert_eq!(
                box_verdict(found.as_slice()),
                Some(false),
                "placed: {found:?}"
            );
        }
        other => panic!("placed as a limit, got {other:?}"),
    }
    let within = geom_core::RigidMotion::translation(Vec3::new(998.0, 0.0, 0.0)).unwrap();
    let near = topo::transform_rigid(&prism, &within).unwrap();
    assert!(
        topo::validate_geometric(&near, tol).is_ok(),
        "its net within the box"
    );
    assert!(topo::session_box_at(&prism, &within, tol).is_ok());
}

/// The box's verdict on `errors`, by class and margin: `("Outside", m)`,
/// `("Unshown", m)`, `("Uncovered", NaN)`, `("Extent", NaN)` where the box
/// holds the body and a carrier's stored extent is past the box the door
/// asks it against, or `("Other", NaN)`.
fn box_class(errors: &[topo::ValidationError]) -> (&'static str, f64) {
    let extent =
        |e: &topo::ValidationError| matches!(e, topo::ValidationError::PastRoundingReach { .. });
    if !errors.is_empty() && errors.iter().all(extent) {
        return ("Extent", f64::NAN);
    }
    match errors {
        [topo::ValidationError::OutsideSessionBox { walls }] => ("Outside", farthest(walls)),
        [topo::ValidationError::SessionBoxUnshown { walls }] => ("Unshown", farthest(walls)),
        [topo::ValidationError::SessionBoxUncovered { .. }] => ("Uncovered", f64::NAN),
        _ => ("Other", f64::NAN),
    }
}

/// The gate's box verdict on `body`: `("Ok", 0)` where it is finished.
fn gate_class(body: &topo::Body<f64>, tol: Tol) -> (&'static str, f64) {
    match topo::validate_geometric(body, tol) {
        Ok(_) => ("Ok", 0.0),
        Err(errors) => box_class(&errors),
    }
}

/// The placing door's box verdict on `home` placed by `at`.
fn door_class(
    home: &topo::Body<f64>,
    at: &geom_core::RigidMotion<f64>,
    tol: Tol,
) -> (&'static str, f64) {
    match topo::session_box_at(home, at, tol) {
        Ok(()) => ("Ok", 0.0),
        Err(topo::MoveError::NotFinished(found)) => box_class(found.as_slice()),
        Err(other) => panic!("the door maps the body: {other:?}"),
    }
}

/// A unit direction.
fn unit(v: Vec3<f64>, tol: Tol) -> geom_core::UnitVec3<f64> {
    geom_core::UnitVec3::new(
        v,
        geom_core::test_support::StandIn::Reading,
        geom_core::Band::linear(tol).unwrap(),
    )
    .unwrap()
}

/// **A torus tilted however little off a world axis is refused past the
/// box by its face's extreme** (reviewer r1's probe). A full torus,
/// `R = 300`, `r = 100`, its seams at the inner and outer equators, its
/// axis turned `θ` off `+y` about `x`, stood so its true largest `y`,
/// `r + R·sin θ`, is past the box by half of `R·sin θ` while every vertex
/// and edge (the seam's top at `r·cos θ` and below) is inside it. Only the
/// face's extreme reaches past, and it is read off the torus's direction
/// off its axis, which cancels to `1 − cos²θ` if spelled `e − a(a·e)`.
/// Refused past the box by that half, to 1e-6 of it, for `θ` from 0.3
/// down to 1e-7; exactly axial, the top circle is the extreme and its
/// height is the seam's, so the edges read it. *Breaks if* the direction
/// off the axis loses its digits near the axis (then `θ ≤ 1e-6` refuses
/// as a limit), or the inside read is dropped.
#[test]
fn a_torus_tilted_off_an_axis_is_refused_past_the_box_by_its_extreme() {
    let tol = Tol::witness();
    let (big, r) = (300.0_f64, 100.0_f64);
    let home = revolved_about_y(
        vec![
            (Point2::new(big - r, 0.0), 1.0),
            (Point2::new(big + r, 0.0), 1.0),
        ],
        Revolution::Full,
        tol,
    );
    for theta in [0.3, 1e-1, 1e-2, 1e-3, 1e-4, 1e-5, 1e-6, 1e-7, 0.0] {
        let turn =
            geom_core::RigidMotion::rotation(unit(Vec3::new(1.0, 0.0, 0.0), tol), theta).unwrap();
        let top = r + big * theta.sin();
        let past = if theta == 0.0 {
            5.0
        } else {
            0.5 * big * theta.sin()
        };
        let at = geom_core::RigidMotion::translation(Vec3::new(0.0, 1000.0 + past - top, 0.0))
            .unwrap()
            .compose(turn)
            .unwrap();
        let image = topo::transform_rigid(&home, &at).unwrap();
        for (door, (class, margin)) in [
            ("gate", gate_class(&image, tol)),
            ("placing door", door_class(&home, &at, tol)),
        ] {
            assert_eq!(class, "Outside", "θ = {theta:e}, {door}: past by {past:e}");
            assert!(
                (margin - past).abs() <= 1e-6 * past,
                "θ = {theta:e}, {door}: past by {past:e}, read {margin:e}"
            );
        }
    }
}

/// **A sphere zone whose carrier's pole alone is past the box is
/// admitted** (reviewer r1). The barrel, a sphere zone `|y| ≤ 30` of a
/// radius-50 sphere capped by discs, centred at `y = 965`, reaches
/// `y = 995` (its top disc); its ball reaches 1015 m, and its `+y` pole is
/// not on the face. So stage 1 (the ball) does not admit it, stage 2 (the
/// zone's own cover) does, and the inside read drops the pole. At
/// `y = 975` its disc is past by 5 m and it is refused as past the box.
/// At the least ε the box admits it at 965 m and the door's ask of its
/// carriers' stored extent refuses it, a limit of the kernel
/// ([`at_the_least_eps_the_scaled_box_is_the_session_box`]). *Breaks if*
/// stage 2 never admits, or a candidate the face does not hold is kept.
#[test]
fn a_zone_whose_pole_alone_is_past_the_box_is_admitted() {
    let tol = Tol::witness();
    let home = revolved_about_y(
        vec![
            (Point2::new(0.0, -30.0), 0.0),
            (Point2::new(40.0, -30.0), 1.0 / 3.0),
            (Point2::new(40.0, 30.0), 0.0),
            (Point2::new(0.0, 30.0), 0.0),
        ],
        Revolution::Full,
        tol,
    );
    // At the least ε the box admits the barrel at 965 m and the door then
    // refuses its carriers' stored extent: its sphere's centre with its
    // radius reaches 1,015 m, and its rims' centres with theirs 1,035 m,
    // past the session box the door asks them against there.
    let admitted = if at_least(tol) { "Extent" } else { "Ok" };
    let at = geom_core::RigidMotion::translation(Vec3::new(0.0, 965.0, 0.0)).unwrap();
    let image = topo::transform_rigid(&home, &at).unwrap();
    assert_eq!(gate_class(&image, tol).0, admitted, "the barrel at 965 m");
    assert_eq!(door_class(&home, &at, tol).0, admitted, "placed at 965 m");
    let far = geom_core::RigidMotion::translation(Vec3::new(0.0, 975.0, 0.0)).unwrap();
    let image = topo::transform_rigid(&home, &far).unwrap();
    for (door, (class, margin)) in [
        ("gate", gate_class(&image, tol)),
        ("placing door", door_class(&home, &far, tol)),
    ] {
        assert!(
            class == "Outside" && (margin - 5.0).abs() < 1e-6,
            "{door}: the barrel at 975 m is 5 m past, read {class} {margin}"
        );
    }
}

/// **An arc edge whose interior alone is past the box refuses past it**
/// (reviewer r1). A cylinder of radius 100 about `(cx, 0)`, its circle
/// four quarter arcs whose ends sit on the diagonals, extruded 1 m: at
/// `cx = 905` its `+x` arc reaches 1005 m at its middle, on no vertex (the
/// vertices reach 975.7 m) and on no face extreme (a cylinder has none).
/// Refused past the box by 5 m, at the arc's certification, which asks
/// the box of the edge with its own points (`OutsideSessionBox`, one
/// margin); at `cx = 895` it is admitted. *Breaks if* certification's ask
/// drops the edge's own points (it would then read the arc's cover alone,
/// a limit, or pass the edge to the finished body). The finished-body
/// fold's own read of an edge's points, which this row held before the
/// ask, is topo's
/// `session_box::tests::a_rim_whose_middle_alone_is_past_the_box_is_refused_past_it`.
#[test]
fn an_arc_whose_middle_alone_is_past_the_box_refuses_past_it() {
    let tol = Tol::witness();
    let b = (core::f64::consts::PI / 8.0).tan();
    let at = |cx: f64| {
        let d = 100.0 / 2.0_f64.sqrt();
        let lp = profile::test_support::bulge_loop(vec![
            (Point2::new(cx + d, -d), b),
            (Point2::new(cx + d, d), b),
            (Point2::new(cx - d, d), b),
            (Point2::new(cx - d, -d), b),
        ]);
        let pf = profile::Profile::new(profile::SketchPlane::xy(), vec![lp])
            .validate(tol)
            .expect("a valid circle");
        sweep::extrude(
            &pf,
            sweep::Extrusion::straight(1.0, sweep::ExtrudeSide::Along),
            tol,
        )
    };
    match at(905.0) {
        Err(e) => {
            let said = format!("{e:?}");
            assert!(
                // The arc's certification asks the box first, so the door
                // refuses at the edge, by one margin.
                said.contains("OutsideSessionBox { margin: MarginDiag(Value(-5"),
                "{said}"
            );
        }
        Ok(_) => panic!("the arc's middle is 5 m past the box"),
    }
    assert!(at(895.0).is_ok(), "inside the box");
}

/// A half turn about `y`, then a move by `x` along `x`.
fn turned_to_face_back(x: f64, tol: Tol) -> geom_core::RigidMotion<f64> {
    let turn = geom_core::RigidMotion::rotation(
        unit(Vec3::new(0.0, 1.0, 0.0), tol),
        core::f64::consts::PI,
    )
    .unwrap();
    geom_core::RigidMotion::translation(Vec3::new(x, 0.0, 0.0))
        .unwrap()
        .compose(turn)
        .unwrap()
}

/// **A wedge running pole to pole is in the box where its points are,
/// though its carrier pokes out** (reviewer r2). A profile revolved
/// 1.1 rad and turned a half turn about `y` to face `−x`, its axis at `x`,
/// reaches no farther than `x`. Three profiles from `(0, −30)` to
/// `(0, 30)`: a semicircle (a ball of radius 30), a shallower arc (a
/// lemon, `R = −22.5`, `r = 37.5`) and a deeper one (an apple,
/// `R = 12.5`, `r = 32.5`). At `x = 990` each carrier reaches 1020 m or
/// more, its face's crest toward `+x` is a point of the carrier the face
/// does not hold, and it is admitted; at `x = 1005` it is refused as past
/// by its axis's true 5 m. At the least ε each is refused at `x = 990` by
/// its carrier's stored extent, 1020, 1050 and 1035 m. (The size is chosen so each certifies at every
/// ε the suite runs.) *Breaks if* a crest the face does not hold is kept,
/// in the support (a limit) or in the inside read (past by 20 m).
#[test]
fn a_wedge_pole_to_pole_is_in_the_box_though_its_carrier_pokes_out() {
    let tol = Tol::witness();
    for (what, bulge, radii) in [
        ("ball", 1.0, 30.0),
        ("lemon", 0.5, 60.0),
        ("apple", 1.5, 45.0),
    ] {
        let wedge = sweep::test_support::try_revolved_about_y_at::<f64>(
            vec![
                (Point2::new(0.0, -30.0), bulge),
                (Point2::new(0.0, 30.0), 0.0),
            ],
            Revolution::Partial(1.1),
            tol,
        )
        .unwrap_or_else(|e| panic!("the {what} wedge revolves: {e:?}"));
        for (x, want) in [
            (990.0, in_the_box(990.0 + radii, tol)),
            (1005.0, ("Outside", 5.0)),
        ] {
            let at = turned_to_face_back(x, tol);
            let image = topo::transform_rigid(&wedge, &at).unwrap();
            for (door, (class, margin)) in [
                ("gate", gate_class(&image, tol)),
                ("placing door", door_class(&wedge, &at, tol)),
            ] {
                assert!(
                    class == want.0 && (want.1.is_nan() || (margin - want.1).abs() < 1e-6),
                    "{door}: the {what} wedge at {x}: read {class} {margin}, want {want:?}"
                );
            }
        }
    }
}

/// **A body that reaches the box's edge exactly is in it**: the box
/// decides on a margin, and only a definitely negative one refuses. A
/// brick `[999, 1000] × [0, 1] × [0, 1]` reaches 1000 m, a margin of
/// zero, and is in the box at the gate and at the placing door; the
/// same brick `1000·ε` farther out, a margin past the band, is not.
/// *Breaks if* a margin within the band is read as past the box.
#[test]
fn a_body_at_the_boxs_edge_is_in_it() {
    let tol = Tol::witness();
    let home = brick::<f64>((-0.5, 0.5), (0.0, 1.0), (0.0, 1.0), tol);
    for (x, inside) in [(999.5, true), (999.5 + 1e3 * tol.eps(), false)] {
        let at = geom_core::RigidMotion::translation(Vec3::new(x, 0.0, 0.0)).unwrap();
        let image = topo::transform_rigid(&home, &at).unwrap();
        for (door, (class, _)) in [
            ("gate", gate_class(&image, tol)),
            ("placing door", door_class(&home, &at, tol)),
        ] {
            assert_eq!(
                class == "Ok",
                inside,
                "{door}: the brick reaching {} m read {class}",
                x + 0.5
            );
        }
    }
}

/// **A ring-torus face a cut leaves is in the box where its points are,
/// though its cover reaches past them.** The bar's cut of the `R = 700`,
/// `r = 50` torus ([`bar_cut_torus`]) is bounded by spiric edges, and reaches
/// `x = 400`. Its torus face's cover is the rectangle those edges' images
/// span, which reaches `x = 461.5`. Moved 560 m along `x` the piece reaches
/// 960 m and that cover 1021.5 m: the piece's support toward `+x` is its
/// boundary's, and it is admitted, at the gate and at the placing door; moved
/// 650 m it reaches 1050 m, and is refused as past by its true 50 m. The
/// cut's plane faces, bounded by the same spiric edges, read within the bar: a
/// spiric edge's cover is its arc's rectangle in its section plane met with
/// the tube. *Breaks if* stage 2 reads a face by its cover alone (a limit), a
/// torus face bounded by such edges reads its whole tube, or a plane face
/// bounded by them does.
#[test]
fn a_ring_torus_face_a_cut_leaves_is_in_the_box_though_its_cover_pokes_out() {
    let tol = Tol::witness();
    let Some(home) = bar_cut_torus(tol) else {
        return;
    };
    let band = geom_core::Band::linear(tol).unwrap();
    verdicts_at(&home, Vec3::new(560.0, 0.0, 0.0), ("Ok", 0.0), tol);
    verdicts_at(&home, Vec3::new(650.0, 0.0, 0.0), ("Outside", 50.0), tol);
    let x = Vec3::new(1.0, 0.0, 0.0);
    for (face, _) in home.faces() {
        let kind = topo::readback::face_carrier_kind(&home, face).unwrap();
        let (lo, hi) = topo::face_cover(&home, face, band)
            .unwrap()
            .range_along(geom_core::Point3::origin(), x);
        match kind {
            geom::SurfaceKind::Torus => assert!(
                (80.0..=100.0).contains(&lo) && (460.0..470.0).contains(&hi),
                "the torus face reads its edges' rectangle: [{lo}, {hi}]"
            ),
            _ => assert!(
                lo >= 100.0 - 1e-6 && hi <= 400.0 + 1e-6,
                "a {kind:?} face of the cut reads within the bar: [{lo}, {hi}]"
            ),
        }
    }
}

/// A lemon about `y`, revolved whole from the arc through `(0, ±30)` of
/// bulge 0.5: radius 37.5, its centre 22.5 m behind the axis, so the
/// sheet's `R = −22.5`. It reaches 15 m off its axis, and its tube
/// `|R| + r = 60` m.
fn lemon(tol: Tol) -> topo::Body<f64> {
    sweep::test_support::try_revolved_about_y_at::<f64>(
        vec![
            (Point2::new(0.0, -30.0), 0.5),
            (Point2::new(0.0, 30.0), 0.0),
        ],
        Revolution::Full,
        tol,
    )
    .expect("the lemon revolves")
}

/// **A spindle body is in the box where its points are, though its tube
/// pokes out, and past it where a point of it is.** The [`lemon`] moved
/// 980 m along `x` reaches 995 m and its tube 1040 m: admitted; moved
/// 990 m, past by its true 5 m. Turned a half turn, so no edge of it
/// faces `+x`, the same: its crest there is a point of its face. Laid
/// along `x`, its apex the farthest: at 965 m it reaches 995 m, at 975 m
/// it is past by 5 m. The same lemon cut square 20 m either side of its
/// middle and laid along `x` at 975 m reaches 995 m, its carrier's apex
/// 1005 m: admitted, since its face does not hold the apex; at 985 m,
/// past by 5 m. At the least ε each admitted pose is then refused by the
/// door's other ask, its spindle's stored extent: a limit of the kernel.
/// *Breaks if* a spindle's crest or apex is not read (a
/// limit), one the face does not hold is kept, or one it holds is
/// dropped (admitted).
#[test]
fn a_lemon_is_in_the_box_where_its_points_are() {
    let tol = Tol::witness();
    let half_angle = (20.0_f64 / 37.5).asin();
    let off = 37.5 * half_angle.cos() - 22.5;
    let barrel = sweep::test_support::try_revolved_about_y_at::<f64>(
        vec![
            (Point2::new(0.0, -20.0), 0.0),
            (Point2::new(off, -20.0), (half_angle / 2.0).tan()),
            (Point2::new(off, 20.0), 0.0),
            (Point2::new(0.0, 20.0), 0.0),
        ],
        Revolution::Full,
        tol,
    )
    .expect("the barrel revolves");
    let turned = |body: &topo::Body<f64>, axis: Vec3<f64>, angle: f64| {
        let turn = geom_core::RigidMotion::rotation(unit(axis, tol), angle).unwrap();
        topo::transform_rigid(body, &turn).unwrap()
    };
    let (y, z) = (Vec3::new(0.0, 1.0, 0.0), Vec3::new(0.0, 0.0, 1.0));
    let quarter = core::f64::consts::FRAC_PI_2;
    let lemon = lemon(tol);
    for (body, inside) in [
        (lemon.clone(), 980.0),
        (turned(&lemon, y, core::f64::consts::PI), 980.0),
        (turned(&lemon, z, quarter), 965.0),
        (turned(&barrel, z, quarter), 975.0),
    ] {
        // The support admits the body; the door then asks its spindle's
        // stored extent, `inside + 60`, which at the least ε passes the
        // bound the door asks it against there.
        let admitted = in_the_box(inside + 60.0, tol);
        verdicts_at(&body, Vec3::new(inside, 0.0, 0.0), admitted, tol);
        let past = Vec3::new(inside + 10.0, 0.0, 0.0);
        verdicts_at(&body, past, ("Outside", 5.0), tol);
    }
}

/// **A slender cone face reads no apex where its lift is decided, cut
/// or not**: a ring revolved from `(0.09, 0)`, `(0.1, 0)`, `(0.1001,
/// 0.1)`, `(0.09, 0.1)`, whose outer wall tapers 0.1 mm over 0.1 m (its
/// apex 100 m off), and the same ring cut by a slab tilted 1.2 rad about
/// `x`, which leaves the wall bounded by plane sections. Each is turned
/// so its axis runs along `x`, its apex toward `+x`, and moved to
/// `x = 980`: it lies within `[979.9, 980]` along `x`, its apex at 1080 m. Each is admitted, at
/// the gate and at the placing door: the cone face's cover is its
/// boundary's hull, its apex out (`topo::cover`'s cone arm). *Breaks if*
/// the cone arm keeps a decided face's apex (then both refuse as the
/// limit 80 m past).
#[test]
fn a_slender_cone_face_reads_no_apex_cut_or_not() {
    let tol = Tol::witness();
    let ring = sweep::test_support::try_revolved_about_y_at::<f64>(
        vec![
            (Point2::new(0.09, 0.0), 0.0),
            (Point2::new(0.1, 0.0), 0.0),
            (Point2::new(0.1001, 0.1), 0.0),
            (Point2::new(0.09, 0.1), 0.0),
        ],
        Revolution::Full,
        tol,
    )
    .expect("the ring revolves");
    let slab = brick::<f64>((-0.2, 0.2), (-0.2, 0.2), (-0.01, 0.01), tol);
    let tilt = geom_core::RigidMotion::translation(Vec3::new(0.0, 0.05, 0.0))
        .unwrap()
        .compose(
            geom_core::RigidMotion::rotation(unit(Vec3::new(1.0, 0.0, 0.0), tol), 1.2).unwrap(),
        )
        .unwrap();
    let slab = finished(
        "the slab",
        topo::transform_rigid(&slab, &tilt).unwrap(),
        tol,
    );
    let cut = topo::intersect(&finished("the ring", ring.clone(), tol), &slab, tol)
        .expect("the slab cuts the ring");
    let cut = cut
        .body()
        .expect("the cut is a body")
        .body
        .clone()
        .into_body();
    // The apex lies at `(0, −100, 0)`; a quarter turn about `z` takes it
    // to `(100, 0, 0)`, then the move to `x = 980`.
    let at = geom_core::RigidMotion::translation(Vec3::new(980.0, 0.0, 0.0))
        .unwrap()
        .compose(
            geom_core::RigidMotion::rotation(
                unit(Vec3::new(0.0, 0.0, 1.0), tol),
                core::f64::consts::FRAC_PI_2,
            )
            .unwrap(),
        )
        .unwrap();
    for (what, home) in [("the ring", &ring), ("the cut ring", &cut)] {
        let image = topo::transform_rigid(home, &at).unwrap();
        for (door, (class, _)) in [
            ("gate", gate_class(&image, tol)),
            ("placing door", door_class(home, &at, tol)),
        ] {
            assert_eq!(class, "Ok", "{what}, {door}: in the box");
        }
    }
}

/// **An approximated surface's face reads its fit's net**: the 2 × 2 × 1
/// block whose top cap wears the certified `Approx` of its plane
/// (`common::approx::box_with_approx_cap`, the only `Approx` face this
/// tree builds; no door mints one) covers the cap by the fit's net,
/// which here spans the cap exactly. So the body stands at the box's
/// wall: moved to reach 999.5 m along `x` it is admitted, at the gate
/// and at the placing door, and the cap's cover along `x` is the net's
/// `[0, 2]`. *Breaks if* the cap comes to read anything but its fit's
/// net (a whole-carrier refusal reads as uncovered here).
#[test]
fn an_approximated_cap_reads_its_fits_net() {
    let tol = Tol::witness();
    let (home, cap) = crate::common::approx::box_with_approx_cap(0.1, 1e-9);
    let band = geom_core::Band::linear(tol).unwrap();
    let (lo, hi) = topo::face_cover(&home, cap, band)
        .unwrap()
        .range_along(geom_core::Point3::origin(), Vec3::new(1.0, 0.0, 0.0));
    assert!(
        lo.abs() < 1e-6 && (hi - 2.0).abs() < 1e-6,
        "the fit's net: [{lo}, {hi}]"
    );
    let at = geom_core::RigidMotion::translation(Vec3::new(997.5, 0.0, 0.0)).unwrap();
    let image = topo::transform_rigid(&home, &at).unwrap();
    for (door, (class, _)) in [
        ("gate", gate_class(&image, tol)),
        ("placing door", door_class(&home, &at, tol)),
    ] {
        assert_eq!(class, "Ok", "{door}: at the wall, in the box");
    }
}

/// A ball of radius `r` about the origin, poled on `y`: a semicircle
/// revolved whole.
fn ball(r: f64, tol: Tol) -> topo::Body<f64> {
    sweep::test_support::try_revolved_about_y_at::<f64>(
        vec![(Point2::new(0.0, -r), 1.0), (Point2::new(0.0, r), 0.0)],
        Revolution::Full,
        tol,
    )
    .expect("the ball revolves")
}

/// The gate's and the placing door's verdicts on `home` moved by `by`,
/// each checked against `want` (its class and margin).
fn verdicts_at(home: &topo::Body<f64>, by: Vec3<f64>, want: (&str, f64), tol: Tol) {
    let at = geom_core::RigidMotion::translation(by).unwrap();
    let image = topo::transform_rigid(home, &at).unwrap();
    for (door, (class, margin)) in [
        ("gate", gate_class(&image, tol)),
        ("placing door", door_class(home, &at, tol)),
    ] {
        assert!(
            class == want.0 && (want.1.is_nan() || (margin - want.1).abs() < 1e-6),
            "{door}, moved by {by:?}: read {class} {margin}, want {want:?}"
        );
    }
}

/// The ball of radius 1.5 poled on `z` cut by the brick `[−1, 1]² × [0,
/// 3]`, unfinished ([`a_ball_a_box_cuts_is_in_the_box_though_its_ball_pokes_out`]).
fn box_cut_ball(tol: Tol) -> topo::Body<f64> {
    let to_z = geom_core::RigidMotion::rotation(
        unit(Vec3::new(1.0, 0.0, 0.0), tol),
        core::f64::consts::FRAC_PI_2,
    )
    .unwrap();
    let ball = finished(
        "the ball",
        topo::transform_rigid(&ball(1.5, tol), &to_z).unwrap(),
        tol,
    );
    let bar = finished(
        "the brick",
        brick::<f64>((-1.0, 1.0), (-1.0, 1.0), (0.0, 3.0), tol),
        tol,
    );
    topo::intersect(&ball, &bar, tol)
        .expect("the brick cuts the ball")
        .body()
        .expect("the cut is a body")
        .body
        .clone()
        .into_body()
}

/// **A ball cut by a box is in the box where its points are, though its
/// cover is the whole ball** (both reviewers of PR 7225's second delta).
/// A ball of radius 1.5 poled on `z`, intersected with the brick
/// `[−1, 1]² × [0, 3]`: its sphere faces are bounded partly by the
/// walls' sections, small circles that are neither latitude rims (circles
/// about the polar axis) nor meridian great circles, so their chart images
/// are not harmonic, `topo::cover` reads no window, and they cover the
/// ball.
/// Moved 998.7 m along `x`, the piece reaches 999.7 m and the ball
/// 1000.2 m: admitted, at the gate and at the placing door; moved
/// 999.2 m, past by its true 0.2 m. *Breaks if* stage 2 reads a face by
/// its cover alone (a limit), or a pole the face does not hold is kept.
#[test]
fn a_ball_a_box_cuts_is_in_the_box_though_its_ball_pokes_out() {
    let tol = Tol::witness();
    let cut = box_cut_ball(tol);
    verdicts_at(&cut, Vec3::new(998.7, 0.0, 0.0), ("Ok", 0.0), tol);
    verdicts_at(&cut, Vec3::new(999.2, 0.0, 0.0), ("Outside", 0.2), tol);
}

/// **A ball cut by a plane tilted to its poles, or square to them, is in
/// the box where its points are** (both reviewers of PR 7225's second
/// delta). A ball of radius 50 poled on `y`, intersected with the half
/// space below a plane 10 m above its centre, turned 0.4 rad about `x`:
/// the rim is a circle tilted to the polar axis, neither a latitude rim
/// nor a meridian great circle, so its chart image is not harmonic; its
/// loop closes through the ball's seam, so its area is not enclosed and it
/// covers the ball. The kept part's top stands
/// 28.29 m above the centre. Lifted 960 m it reaches 988.3 m and the ball
/// 1010 m: admitted, at the gate and at the placing door; lifted 985 m,
/// past by its true 13.29 m. The same ball cut by the plane square to its
/// poles is admitted lifted 960 m and 985 m. At the least ε a ball's
/// stored extent, 1,010 m and 1,035 m, is then refused by the door's other
/// ask, a limit of the kernel. *Breaks if* stage 2 reads
/// the tilted cut's face by its cover alone (a limit at 960 m), or a pole
/// the face does not hold is kept.
#[test]
fn a_ball_cut_by_a_plane_is_in_the_box_though_its_ball_pokes_out() {
    let tol = Tol::witness();
    let cut_at = |tilt: f64| {
        let slab = brick::<f64>((-100.0, 100.0), (-100.0, 10.0), (-100.0, 100.0), tol);
        let turn =
            geom_core::RigidMotion::rotation(unit(Vec3::new(1.0, 0.0, 0.0), tol), tilt).unwrap();
        let slab = finished(
            "the half space",
            topo::transform_rigid(&slab, &turn).unwrap(),
            tol,
        );
        let cut = topo::intersect(&finished("the ball", ball(50.0, tol), tol), &slab, tol)
            .expect("the plane cuts the ball");
        cut.body()
            .expect("the cut is a body")
            .body
            .clone()
            .into_body()
    };
    let tilted = cut_at(0.4);
    // The support admits either cut lifted 960 m; the door then asks its
    // sphere's stored extent, `dy + 50`, which at the least ε passes the
    // session box the door asks it against there.
    let lifted = |dy: f64| {
        if dy + 50.0 > bound(tol) {
            ("Extent", f64::NAN)
        } else {
            ("Ok", 0.0)
        }
    };
    verdicts_at(&tilted, Vec3::new(0.0, 960.0, 0.0), lifted(960.0), tol);
    let at = geom_core::RigidMotion::translation(Vec3::new(0.0, 985.0, 0.0)).unwrap();
    let (class, margin) = gate_class(&topo::transform_rigid(&tilted, &at).unwrap(), tol);
    assert!(
        class == "Outside" && (margin - 13.288).abs() < 1e-3,
        "lifted 985 m the tilted cut is past by its true reach: {class} {margin}"
    );
    let square = cut_at(0.0);
    for dy in [960.0, 985.0] {
        verdicts_at(&square, Vec3::new(0.0, dy, 0.0), lifted(dy), tol);
    }
}

/// **The free move's body half moves a body in the box, and refuses one
/// past it by its true overshoot** (IDENTITY DI5, PR 7921: the viewer's
/// free move asks [`topo::session_box_at`] of each body it would draw).
/// Each body's carriers poke out of the box where it is admitted: the
/// ball a brick cuts moved 998.7 m along `x` (its ball 1000.2 m), the
/// [`lemon`] moved 980 m (its tube 1040 m) and the torus a bar cuts moved
/// 300 m (its tube 1050 m); each is refused as past, by its own reach,
/// moved farther. At the least ε the lemon is refused where it is admitted
/// otherwise, by its spindle's stored extent, 1040 m, and the torus is
/// refused at home. *Breaks if* any of these faces reads its carrier's
/// region alone (a limit).
#[test]
fn a_free_move_of_a_body_reads_the_bodys_own_reach() {
    let tol = Tol::witness();
    let mut cases = vec![
        ("the cut ball", box_cut_ball(tol), 998.7, ("Ok", 0.0)),
        ("the cut ball", box_cut_ball(tol), 999.2, ("Outside", 0.2)),
        ("the lemon", lemon(tol), 980.0, in_the_box(1040.0, tol)),
        ("the lemon", lemon(tol), 990.0, ("Outside", 5.0)),
    ];
    if let Some(torus) = bar_cut_torus(tol) {
        cases.push(("the cut torus", torus.clone(), 300.0, ("Ok", 0.0)));
        cases.push(("the cut torus", torus, 650.0, ("Outside", 50.0)));
    }
    for (what, home, dx, want) in cases {
        let at = geom_core::RigidMotion::translation(Vec3::new(dx, 0.0, 0.0)).unwrap();
        let (class, margin) = door_class(&home, &at, tol);
        assert!(
            class == want.0 && (want.1.is_nan() || (margin - want.1).abs() < 1e-6),
            "{what} moved {dx} m: read {class} {margin}, want {want:?}"
        );
    }
}

/// **A body whose farthest point is inside a spindle face is past the box
/// a millimetre past it, and in it a millimetre short.** The spindle faces
/// PR 7225's differential refused as limits: a football's wall between two
/// cones (`R = 30`, `r = 50`), a disc's bulged rim (`R = 7.5`,
/// `r = 32.5`), a lens's outer arc (`R = 12.5`, `r = 32.5`) and the dome of
/// a frustum (`R = −30`, `r = 50`). Each is stood with a direction of its
/// profile plane toward `+x`, the farthest point `R·s + r` out from its
/// circle's centre, off every edge. At the least ε the lens and the dome are
/// refused a millimetre short too, by a wall's stored extent (1131 and
/// 1051 m). *Breaks if* a spindle's crest is not
/// read, or not placed on such a face (both a limit).
#[test]
fn a_spindle_faces_crest_decides_the_box_to_a_millimetre() {
    let tol = Tol::witness();
    let p = Point2::new;
    let third = 1.0 / 3.0;
    // The dome's arc about `(−30, −10)` from `(10, 20)` to `(0, 30)`.
    let dome = ((1.0_f64.atan2(0.75) - 0.75_f64.atan()) / 4.0).tan();
    // Each: its profile, its circle `(R, height, r)`, the sine and
    // cosine off the axis of its direction, and the most any of its walls'
    // radii sum to: the lens's inner arc is of radius 78 about `(97, 0)`.
    let bodies = [
        (
            "football",
            vec![
                (p(0.0, -100.0), 0.0),
                (p(70.0, -30.0), third),
                (p(70.0, 30.0), 0.0),
                (p(0.0, 100.0), 0.0),
            ],
            (30.0, 0.0, 50.0),
            (0.96, 0.28),
            80.0,
        ),
        (
            "bulged disc",
            vec![
                (p(0.0, -30.0), 0.0),
                (p(20.0, -30.0), 2.0 / 3.0),
                (p(20.0, 30.0), 0.0),
                (p(0.0, 30.0), 0.0),
            ],
            (7.5, 0.0, 32.5),
            (0.96, 0.28),
            40.0,
        ),
        (
            "lens",
            vec![(p(25.0, -30.0), 2.0 / 3.0), (p(25.0, 30.0), 0.2)],
            (12.5, 0.0, 32.5),
            (0.96, 0.28),
            175.0,
        ),
        (
            "domed frustum",
            vec![
                (p(0.0, -20.0), 0.0),
                (p(20.0, -20.0), 0.0),
                (p(10.0, 20.0), dome),
                (p(0.0, 30.0), 0.0),
            ],
            (-30.0, -10.0, 50.0),
            (0.7, 0.51_f64.sqrt()),
            80.0,
        ),
    ];
    for (what, profile, (major, height, minor), (s, t), radii) in bodies {
        let home =
            sweep::test_support::try_revolved_about_y_at::<f64>(profile, Revolution::Full, tol)
                .unwrap_or_else(|e| panic!("the {what} revolves: {e:?}"));
        // The revolve's seam lies in the profile's half plane: a turn about
        // the axis first takes it off the crest.
        let about = |axis, angle| geom_core::RigidMotion::rotation(unit(axis, tol), angle).unwrap();
        let turn = about(Vec3::new(0.0, 0.0, 1.0), -t.atan2(s))
            .compose(about(Vec3::new(0.0, 1.0, 0.0), 2.0))
            .unwrap();
        let turned = topo::transform_rigid(&home, &turn).unwrap();
        let far = major * s + height * t + minor;
        let by = |d: f64| Vec3::new(1000.0 + d - far, 0.0, 0.0);
        // Its circle's centre stands `height·t` along `x` from the body's
        // middle.
        let extent = by(-1e-3).x + height * t + radii;
        verdicts_at(&turned, by(-1e-3), in_the_box(extent, tol), tol);
        verdicts_at(&turned, by(1e-3), ("Outside", 1e-3), tol);
    }
}

/// **A full revolve inside the session box builds with its rim on the
/// box's face, tier-3 valid**: the cone `(0, 0)`, `(1000·tan 45°, 0)`, `(0, 1000)`
/// revolved whole about `y` lies wholly inside the box, its rim vertex
/// at `(1000, 0, 0)`. The revolve's seam joints have no carrier, so the
/// box is asked of no region the cone does not occupy. At ε 1e-12 the
/// cone stops earlier, on limb 2's kernel limit at another edge
/// (`work/tesslane/a-large-right-cone-does-not-revolve-at-fine-eps-and-its-volume-is-unread-at-the-default.md`),
/// and the row stands down there.
#[test]
fn a_full_revolved_cone_with_its_rim_on_the_boxs_face_builds() {
    if Tol::witness().eps() < 1e-10 {
        test_utils::vacuity::stood_down(
            "a_full_revolved_cone_with_its_rim_on_the_boxs_face_builds",
            "at ε 1e-12 the 1000 cone stops on limb 2's kernel limit before its seam",
        );
        return;
    }
    let rim = 1000.0 * 45f64.to_radians().tan();
    let got = sweep::test_support::try_revolved_about_y_at::<f64>(
        vec![
            (Point2::new(0.0, 0.0), 0.0),
            (Point2::new(rim, 0.0), 0.0),
            (Point2::new(0.0, 1000.0), 0.0),
        ],
        Revolution::Full,
        Tol::witness(),
    );
    let body = got.unwrap_or_else(|e| panic!("the cone builds: {e:?}"));
    topo::validate_geometric(&body, Tol::witness())
        .unwrap_or_else(|e| panic!("the cone is tier-3 valid: {e:?}"));
}

/// The half-extent of the box the session-box door asks a carrier's
/// stored extent against, at the run's tolerance (the geom-core README,
/// "Stored lengths").
fn bound(tol: Tol) -> f64 {
    geom_core::tolerance::stored_extent_bound(tol.eps(), tol.k())
}

/// **The box's verdict on a body whose points are in it**, its farthest
/// stored point with its radii `extent` out: admitted where the scaled box
/// holds that, and otherwise refused by the door's other ask, a limit of
/// the kernel, as at the least ε for a body near the box's edge.
fn in_the_box(extent: f64, tol: Tol) -> (&'static str, f64) {
    if extent > bound(tol) {
        ("Extent", f64::NAN)
    } else {
        ("Ok", 0.0)
    }
}

/// Whether the run is at the least admitted ε.
fn at_least(tol: Tol) -> bool {
    test_utils::eps_row(tol.eps()) == "least"
}

/// **The door's verdict on a body**: `Ok(())` where it builds and passes
/// the finished-body gate, `Err(words)` where it is refused as a carrier
/// whose stored extent is past the scaled box, naming `point`.
///
/// # Panics
///
/// Where it is refused for anything else.
fn extent_verdict(
    got: Result<topo::Body<f64>, String>,
    point: geom::StoredPoint,
    tol: Tol,
) -> Result<(), String> {
    let words = match got {
        Ok(body) => match topo::validate_geometric(&body, tol) {
            Ok(_) => return Ok(()),
            Err(errors) => {
                assert!(
                    errors
                        .iter()
                        .all(|e| matches!(e, topo::ValidationError::PastRoundingReach { .. })),
                    "built, the body is refused by its stored extent alone: {errors:?}"
                );
                format!("{}", errors[0])
            }
        },
        Err(words) => words,
    };
    assert!(
        words.contains(&format!("its carrier stores {point} reaching"))
            && words.contains("a limit of the kernel")
            && words.contains("may indicate a kernel bug"),
        "refused as a carrier's stored extent at {point}, a limit of the kernel: {words}"
    );
    Err(words)
}

/// **A slab with one round side near the box's centre**: the sketch
/// `[−c, c] × [0, 1]` on `xy` whose side along `x` is an arc of radius
/// `r` bulging to `−y`, extruded 1 m along `z`. Every point of the piece
/// lies within `c + 1` of the origin; its cylinder's axis stands about
/// `r` out along `y`, so its stored extent reaches about `2r` along `y`.
/// `Err` holds the words of the sketch's or the extrusion's refusal.
fn arc_slab(r: f64, c: f64, tol: Tol) -> Result<topo::Body<f64>, String> {
    let bulge = (0.5 * (c / r).asin()).tan();
    let lp = profile::test_support::bulge_loop(vec![
        (Point2::new(-c, 0.0), bulge),
        (Point2::new(c, 0.0), 0.0),
        (Point2::new(c, 1.0), 0.0),
        (Point2::new(-c, 1.0), 0.0),
    ]);
    let read = geom_brep::recourse::Reading::Build;
    let pf = profile::Profile::new(profile::SketchPlane::xy(), vec![lp])
        .validate(tol)
        .map_err(|e| format!("the sketch: {e:?}"))?;
    sweep::extrude(
        &pf,
        sweep::Extrusion::straight(1.0, sweep::ExtrudeSide::Along),
        tol,
    )
    .map(|made| made.body.into_body())
    .map_err(|e| e.render(read))
}

/// **A round piece near the middle is asked its carrier's stored extent,
/// at the scaled box's edge** (the geom-core README, "Stored lengths"):
/// a slab 600 m across near the origin whose one side is an arc of
/// radius `r`, its stored extent reaching about `2r` along
/// `y`. At the default ε, where the scaled box's half-extent is about
/// 731 km, the slab of radius 365 km (reaching 730 km) builds and passes
/// the finished-body gate, and the slab of radius 366 km (reaching
/// 732 km) is refused, a limit of the kernel naming its arc edge's
/// centre, minted before the wall; so is one of radius 700 km, whose
/// every length the bound would hold alone, so that the sketch admits it. At 1e-6 each builds. At the least ε the sketch
/// refuses an arc of these radii before the door is asked, and the row
/// stands down. *Breaks if* the door's bound moves by a part in 400 at
/// the default ε, or asks each stored length alone (the 366 km and
/// 700 km slabs build), or reads the radius along the diagonal.
#[test]
fn a_round_piece_near_the_middle_is_asked_its_carriers_extent() {
    let tol = Tol::witness();
    if at_least(tol) {
        test_utils::vacuity::stood_down(
            "a_round_piece_near_the_middle_is_asked_its_carriers_extent",
            "at the least ε the sketch refuses an arc of 365 km radius before the door",
        );
        return;
    }
    let b = bound(tol);
    for r in [365e3, 366e3, 7e5] {
        let builds = extent_verdict(arc_slab(r, 300.0, tol), Centre, tol).is_ok();
        assert_eq!(
            builds,
            2.0 * r < b,
            "the slab of radius {r:e} m at the scaled box's half-extent {b:e} m"
        );
    }
}

/// **A 5 km mirror and a 900 m one build at 1e-9 and are refused at the
/// least ε** (the geom-core README, "Stored lengths"): slabs 20 m across
/// whose one side is an arc of that radius. The 900 m arc's stored extent
/// reaches about 1.8 km along `y`, past the session box, so the door
/// refuses it as a limit of the kernel naming its edge's centre. The 5 km
/// arc's radius alone is past the bound, so the sketch refuses it first.
/// *Breaks if* the door's box at the least ε grows twofold, the sketch
/// admits the 5 km arc there, or either stops building at the default ε.
#[test]
fn a_5_km_mirror_builds_at_1e_9_and_is_refused_at_the_least_eps() {
    let tol = Tol::witness();
    let got = extent_verdict(arc_slab(900.0, 10.0, tol), Centre, tol);
    assert_eq!(got.is_ok(), !at_least(tol), "the 900 m mirror: {got:?}");
    let far = arc_slab(5e3, 10.0, tol);
    if at_least(tol) {
        assert!(
            matches!(&far, Err(words) if words.contains("ArcPastRoundingReach")),
            "the 5 km mirror's sketch: {far:?}"
        );
    } else {
        let got = extent_verdict(far, Centre, tol);
        assert!(got.is_ok(), "the 5 km mirror: {got:?}");
    }
}

/// **At the least ε the scaled box is the session box itself**: the
/// barrel of [`a_zone_whose_pole_alone_is_past_the_box_is_admitted`], a
/// zone of a sphere of radius 50 m capped by discs of radius 40 m, 30 m
/// either side of its centre. A rim's stored extent, its centre with its
/// radius along each axis, reaches 70 m past the barrel's centre along
/// `y`, the sphere's 50 m. Moved 925 m along `y`, its extent reaches
/// 995 m: it builds and passes the finished-body gate at every ε. Moved
/// 935 m, its extent reaches 1,005 m, its piece still 35 m inside the box:
/// it is refused at the least ε as a limit of the kernel naming a centre,
/// and builds at every other. (The least ε the run is configured at,
/// rounded to three digits, scales the box by 1.0019: 1,001.9 m.)
/// *Breaks if* the door's box at the least ε is not the session box by
/// 5 m either way.
#[test]
fn at_the_least_eps_the_scaled_box_is_the_session_box() {
    let tol = Tol::witness();
    let home = revolved_about_y(
        vec![
            (Point2::new(0.0, -30.0), 0.0),
            (Point2::new(40.0, -30.0), 1.0 / 3.0),
            (Point2::new(40.0, 30.0), 0.0),
            (Point2::new(0.0, 30.0), 0.0),
        ],
        Revolution::Full,
        tol,
    );
    for (centre, want) in [(925.0, true), (935.0, !at_least(tol))] {
        let at = geom_core::RigidMotion::translation(Vec3::new(0.0, centre, 0.0)).unwrap();
        let image = topo::transform_rigid(&home, &at).unwrap();
        let got = extent_verdict(Ok(image), Centre, tol);
        assert_eq!(
            got.is_ok(),
            want,
            "the barrel moved to y = {centre}: {got:?}"
        );
    }
}

/// **A cone's apex is not asked, so a slender tank builds** (the
/// geom-core README, "Stored lengths"): a frustum of radius 100 m
/// tapering 0.3 mm over its 10 m height, whose cone's apex stands about
/// 3,300 km off, past the default ε's rounding reach, builds and passes
/// the finished-body gate at the default ε and at 1e-6 (at the least ε
/// its wall's chart residual refuses it first); a frustum of radius 1 m
/// whose apex stands twice the run's reach off builds at every ε.
/// *Breaks if* the door asks a cone's apex.
#[test]
fn a_slender_tank_whose_apex_stands_past_the_reach_builds() {
    let tol = Tol::witness();
    let frustum = |radius: f64, taper: f64, height: f64| {
        sweep::test_support::try_revolved_about_y_at(
            vec![
                (Point2::new(0.0, 0.0), 0.0),
                (Point2::new(radius, 0.0), 0.0),
                (Point2::new(radius - taper, height), 0.0),
                (Point2::new(0.0, height), 0.0),
            ],
            Revolution::Full,
            tol,
        )
    };
    // At the least ε the tank's wall does not certify: a chart residual of
    // 0.47 nm on an edge of the 100 m frustum, past that ε's band, a
    // refusal of its own before any extent is asked.
    match frustum(100.0, 3e-4, 10.0) {
        Ok(tank) => assert!(
            !at_least(tol) && topo::validate_geometric(&tank, tol).is_ok(),
            "the tank builds and passes the finished-body gate, except at the least ε"
        ),
        Err(e) => assert!(
            at_least(tol) && format!("{e:?}").contains("ResidualExceeded"),
            "only at the least ε, and only by its chart residual: {e:?}"
        ),
    }
    let far = frustum(1.0, -0.5 / tol.rounding_reach().get(), 1.0)
        .expect("a frustum whose apex stands twice the reach off builds");
    assert!(
        topo::validate_geometric(&far, tol).is_ok(),
        "the far-apexed frustum passes the finished-body gate"
    );
}
