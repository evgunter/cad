//! **The face reaches read the face's cover**: rows a reading of the
//! boundary alone fails ([`super::face_reach_from`],
//! [`super::face_range_along`], [`super::axial_range`],
//! [`super::cone_region_reach`]), and a ruled face with no bounding loop.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Band, Point3, Tol, Vec3};

fn band() -> Band {
    Band::linear(Tol::witness()).expect("the witness tolerance is a band")
}

/// The farthest the boundary alone stands from `at`: each boundary
/// edge's cover's far distance, what a boundary-only reach reads.
fn boundary_far(body: &crate::Body<f64>, face: crate::entity::FaceKey, at: Point3<f64>) -> f64 {
    let cover = super::boundary_cover(body, body.proven_face(face)).unwrap();
    cover.farthest_from(&geom::cover::Site::Point(at))
}

/// **A sphere cap past a hemisphere reaches its rim point's antipode**
/// (GERM's worked case). The unit sphere's cap below latitude 30°,
/// read from a rim point: its rim levers `2ρ ≈ 1.73`, and the cap holds
/// the rim point's antipode, 2 away. The face's cover reads 2.
#[test]
fn a_sphere_cap_past_a_hemisphere_reaches_its_rims_antipode() {
    let z = 0.5_f64;
    let (body, face) = crate::test_support_fixtures::sphere_cap(z, Tol::witness());
    let rim = Point3::new((1.0 - z.powi(2)).sqrt(), 0.0, z);
    let far = super::face_reach_from(&body, face, rim, band())
        .unwrap()
        .length();
    let edge = boundary_far(&body, face, rim);
    assert!(
        edge < 1.8,
        "the fixture: the rim alone reaches {edge} from its point"
    );
    assert!(
        far >= 2.0 - 1e-12,
        "the cap reaches {far} from its rim point, short of the antipode's 2"
    );
}

/// **The ball holding a face is read about the point asked, out to the
/// face's far side**: the cap of [`a_sphere_cap_past_a_hemisphere_reaches_its_rims_antipode`]
/// read from its rim point holds the antipode, 2 away, on its surface to
/// rounding, and leaves a point 2.5 out beyond the antipode outside. Red
/// against the ball the cover names about its own centre (centred off
/// the rim point), and against a radius read from the boundary alone
/// (about 1.73, which leaves the antipode out).
#[test]
fn the_ball_holding_a_face_is_read_about_the_point_asked() {
    let z = 0.5_f64;
    let (body, face) = crate::test_support_fixtures::sphere_cap(z, Tol::witness());
    let rim = Point3::new((1.0 - z.powi(2)).sqrt(), 0.0, z);
    let ball = super::face_ball_about(&body, face, rim, band()).unwrap();
    assert!(
        ball.center().equals_exactly(rim),
        "the ball is read about the point asked"
    );
    let antipode = Point3::origin() - (rim - Point3::origin());
    assert!(
        ball.stand_off(antipode) <= 1e-12,
        "the antipode stands {} off the ball",
        ball.stand_off(antipode)
    );
    let beyond = rim + (antipode - rim) * 1.25;
    assert!(
        ball.stand_off(beyond) > 0.4,
        "a point 2.5 from the rim stands {} off the ball",
        ball.stand_off(beyond)
    );
}

/// **A sphere cap's axial range runs from its rim to its pole**: the cap
/// below `z` holds the south pole, `z + 1` down the axis from its rim,
/// where its boundary reaches nothing, and ends at its rim the other way,
/// for a cap short of a hemisphere and one past it.
#[test]
fn a_sphere_caps_axial_range_runs_from_its_rim_to_its_pole() {
    for z in [-0.5_f64, 0.5] {
        let (body, face) = crate::test_support_fixtures::sphere_cap(z, Tol::witness());
        let rim = Point3::new((1.0 - z.powi(2)).sqrt(), 0.0, z);
        let (below, above) = super::axial_range(
            &super::face_cover(&body, face, band()).unwrap(),
            rim,
            Vec3::unit_z(),
        );
        let slack = 1e-12 + 8.0 * Tol::witness().eps();
        assert!(
            (below - (z + 1.0)).abs() <= 1e-12 && (0.0..=slack).contains(&above),
            "the cap below z = {z} reaches {below} below its rim and {above} above it"
        );
    }
}

/// **A cone cap holding its apex reaches it along the axis**: the cap
/// of half-angle 1/2 below its rim at `z = 1` holds the apex, which no
/// boundary point reaches. Its window from the apex runs from 0 to 1,
/// and the plane×cone reach from a rim point reaches the apex below it.
#[test]
fn a_cone_cap_holding_its_apex_reaches_it_along_the_axis() {
    let (body, face) = crate::test_support_fixtures::cone_cap(0.5, 1.0, Tol::witness());
    let cone = body.proven_face(face).surface().unwrap().clone();
    let (lo, hi) =
        super::face_range_along(&body, face, Point3::origin(), Vec3::unit_z(), band()).unwrap();
    assert!(
        lo <= 1e-12 && (hi - 1.0).abs() <= 1e-9,
        "the cap's window from its apex is [{lo}, {hi}], not [0, 1]"
    );
    let rim = Point3::new(0.5_f64.tan(), 0.0, 1.0);
    let cover = super::face_cover(&body, face, band()).unwrap();
    let lever = geom_brep::ExtentBall::of_cover_from(Some(&cover), rim).lever();
    let geom_brep::Reach::Face { below, .. } =
        super::cone_region_reach(&cover, rim, (&cone, None), lever)
    else {
        panic!("a cone face's reach is a face's")
    };
    assert!(
        below >= 1.0 - 1e-9,
        "the reach from the rim runs {below} down the axis, short of the apex"
    );
}

/// The minted cover's nearest distance from `p`.
fn minted_near(
    surface: &geom::Surface<f64>,
    boundary: &[(geom::Curve3<f64>, f64, f64)],
    points: &[Point3<f64>],
    p: Point3<f64>,
) -> f64 {
    let cover = super::minted_face_cover(surface, boundary, points, band()).unwrap();
    cover.nearest_from(&geom::cover::Site::Point(p))
}

/// **A minted elliptic wall's cover holds the wall between its rims**: a
/// quarter wall's middle, far up its ruling from both rims, is in the hull
/// of its boundary alone.
#[test]
fn a_minted_elliptic_walls_cover_holds_its_rulings() {
    use core::f64::consts::FRAC_PI_2;
    use geom_core::UnitVec3;
    let tol = geom_core::Tol::witness();
    let wall = geom::Surface::EllipticCylinder {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        section: geom::SectionAxes::fixture(3.0, 1.0, tol),
    };
    let rim = |z: f64| {
        geom::Curve3::Ellipse(geom::Ellipse::new(
            geom::Frame::new(Point3::new(0.0, 0.0, z), Vec3::unit_z(), Vec3::unit_x()),
            geom_core::Size::fixture(3.0),
            geom_core::Size::fixture(1.0),
        ))
    };
    let ruling = |u: f64| geom::Curve3::line(wall.eval(u, 0.0), UnitVec3::exact_z());
    let boundary = [
        (rim(0.0), 0.0, FRAC_PI_2),
        (ruling(FRAC_PI_2), 0.0, 4.0),
        (rim(4.0), 0.0, FRAC_PI_2),
        (ruling(0.0), 0.0, 4.0),
    ];
    let points = [wall.eval(0.0, 0.0), wall.eval(FRAC_PI_2, 4.0)];
    for v in [0.5, 2.0, 3.5] {
        let near = minted_near(&wall, &boundary, &points, wall.eval(0.8, v));
        assert!(near <= 1e-12, "the wall at {v} stands {near} off its cover");
    }
}

/// **A minted plane face's cover holds the face**: a unit square's
/// centre, in none of its four edges' covers, is in their convex hull.
/// A cover of the first edge alone, or the union of the four, misses it.
#[test]
fn a_minted_plane_faces_cover_holds_its_interior() {
    use geom_core::UnitVec3;
    let corners = [
        Point3::new(0.0, 0.0, 0.0),
        Point3::new(1.0, 0.0, 0.0),
        Point3::new(1.0, 1.0, 0.0),
        Point3::new(0.0, 1.0, 0.0),
    ];
    let boundary: Vec<_> = (0..4)
        .map(|i| {
            let (a, b) = (corners[i], corners[(i + 1) % 4]);
            (geom::Curve3::line(a, UnitVec3::along(b - a)), 0.0, 1.0)
        })
        .collect();
    let plane = geom::Surface::Plane {
        frame: geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
    };
    let near = minted_near(&plane, &boundary, &corners, Point3::new(0.5, 0.5, 0.0));
    assert!(
        near <= 1e-12,
        "the square's centre stands {near} off its cover"
    );
    // A half disc, its chord first: its arc bulges past its two points,
    // so a point inside it is held only by the hull of both arcs.
    let (a, b) = (Point3::new(-1.0, 0.0, 0.0), Point3::new(1.0, 0.0, 0.0));
    let half_disc = [
        (geom::Curve3::line(a, UnitVec3::exact_x()), 0.0, 2.0),
        (
            geom::Curve3::circle(
                Point3::origin(),
                Vec3::unit_z(),
                geom_core::Size::fixture(1.0),
                Vec3::unit_x(),
            ),
            0.0,
            core::f64::consts::PI,
        ),
    ];
    let near = minted_near(&plane, &half_disc, &[a, b], Point3::new(0.0, 0.5, 0.0));
    assert!(
        near <= 1e-12,
        "the half disc's inside stands {near} off its cover"
    );
}

/// **A minted cone face's cover holds the apex**: a face on a cone
/// lies on rulings that can end at the apex, which its rim's hull does
/// not hold.
#[test]
fn a_minted_cone_faces_cover_holds_its_apex() {
    let (half, h) = (0.5_f64, 1.0_f64);
    let r = h * half.tan();
    let rim = (
        geom::Curve3::circle(
            Point3::new(0.0, 0.0, h),
            Vec3::unit_z(),
            geom_core::Size::fixture(r),
            Vec3::unit_x(),
        ),
        0.0,
        core::f64::consts::TAU,
    );
    let cone = geom::Surface::Cone(geom::Cone::at_apex(
        geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x()),
        geom::ConeSlope::fixture_half_angle(half),
    ));
    let near = minted_near(&cone, &[rim], &[Point3::new(r, 0.0, h)], Point3::origin());
    assert!(
        near <= 1e-12,
        "the apex stands {near} off the cone face's cover"
    );
}

/// **A proof is asked of a point only where the number leaves it
/// undecided**, at a symbolic scalar: at a parameter's own value none is
/// asked of a point the cover holds, nor of one a metre off it; over a wide
/// box, where a point's coordinate is a constant in a spelling that cancels,
/// one is. Red where the first is asked as a value, and where the last is
/// asked as a bound alone.
#[test]
fn a_held_point_is_asked_for_a_proof_only_where_its_number_is_undecided() {
    use geom_core::sym::{ParamSymbol, SymBudget, profile, with_session};
    use geom_core::{Interval, Real as _, Sym};
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 16,
    };
    let read = |(lo, hi): (f64, f64), off: f64| {
        with_session(budget, || {
            let over = Interval::from_bounds(lo, hi);
            let x = Sym::param_over(ParamSymbol::new(1), over, lo, hi);
            let (zero, one) = (Sym::from_f64(0.0), Sym::from_f64(1.0));
            // Zero, which no first order over a wide box shows.
            let nothing = (x + one).powi(2) - (x.powi(2) + x + x + one);
            let cover = geom::cover::Cover::points(vec![Point3::origin()]).unwrap();
            let point = Point3::new(nothing + Sym::from_f64(off), zero, zero);
            profile::start_profile();
            let built = super::Built { cover, on: None };
            let held = super::holds_points(&built, &[point], band());
            (held, profile::take_profile().walk_ledger().is_empty())
        })
        .0
    };
    assert_eq!(read((0.3, 0.3), 0.0), (true, true), "held, by its number");
    assert_eq!(read((0.3, 0.3), 1.0), (false, true), "off, by its number");
    assert!(!read((0.0, 8.0), 1.0).1, "undecided, and no proof asked");
}

/// **A point of a wall whose radius has a tolerance is held by its residual**:
/// a point at `0.5 ± 1e-3` from the axis of a wall of that radius. The wall's
/// distance from it is a norm less a radius, wider than the band over the box;
/// the residual cancels it. Held, and nothing on the record. A point up to
/// twenty zeros off the wall over the same box is decided by neither: it is
/// taken as held and its escalation stands, on the record of a point of the box
/// that is as far as the gap too. Red where the residual is not asked, and where
/// an open point is let go in silence.
#[test]
fn a_point_of_a_wall_with_a_tolerance_is_held_and_one_that_may_stand_off_it_is_open() {
    use geom_core::k_stats::Bracket;
    use geom_core::sym::{ParamSymbol, SymBudget, with_session};
    use geom_core::{Decide, Interval, Real as _, Sym};

    /// Whether the point `off` the wall of radius `r` is held, what each of
    /// the two ways would be asked (`true` with the surface), and what the
    /// record keeps.
    fn read<T: Decide>(r: T, off: T, residual: bool) -> (bool, super::holds_asked::Asked, usize) {
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let radius = geom::Radius::fixture(r, Tol::witness());
        let wall = geom::Surface::Cylinder { frame, radius };
        let (c, s) = (T::from_f64(0.8), T::from_f64(0.6));
        let at = |r: T, h: f64| Point3::new(r * c, r * s, T::from_f64(h));
        let ends = geom::cover::Cover::points(vec![at(r, 0.0), at(r, 1.0)]).unwrap();
        let cover = geom::cover::Cover::wall(&frame, r, &ends).unwrap();
        let bracket = Bracket::open();
        let (held, asked) = super::holds_asked::during(|| {
            let on = residual.then_some(&wall);
            super::holds_points(&super::Built { cover, on }, &[at(r + off, 0.0)], band())
        });
        let left = bracket.finish();
        assert!(left.verdicts.is_empty(), "a decided point is on no record");
        (held, asked, left.escalations.len())
    }
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 16,
    };
    let half = 1e-3;
    let [on, by_distance, astray] = with_session(budget, || {
        let over = Interval::from_bounds(-half, half);
        let s = Sym::param_over(ParamSymbol::new(1), over, -half, half);
        let r = Sym::from_f64(0.5) + s;
        // From nothing to twenty zeros.
        let off =
            (Sym::from_f64(1.0) + s / Sym::from_f64(half)) * Sym::from_f64(10.0 * band().zero());
        let nothing = Sym::from_f64(0.0);
        [
            read(r, nothing, true),
            read(r, nothing, false),
            read(r, off, true),
        ]
    })
    .0;
    let open = super::holds_asked::Asked {
        open: 1,
        ..Default::default()
    };
    assert_eq!((on.0, on.1.held, on.2), (true, 1, 0), "on the wall");
    assert_eq!(by_distance, (true, open, 1), "by its distance alone");
    assert_eq!(astray, (true, open, 1), "off the wall at some members");
    // In the gap at a point: neither way decides it there.
    let gap = f64::midpoint(band().zero(), band().escalate());
    assert_eq!(read(0.5_f64, gap, true), (true, open, 1), "in the gap");
    let off = read(0.5_f64, 1e-2, true);
    assert_eq!((off.0, off.1.off, off.2), (false, 1, 0), "a centimetre off");
}

/// **A point slid along its sphere past the face's window is not answered by
/// the sphere**: the window is read off the face's pcurves, so the point is on
/// the surface and outside the cover. At a member twenty zeros past the window
/// there is no bound from above; over the box from the window to there the
/// question stands. Red where the residual speaks for a window.
#[test]
fn a_point_slid_past_a_sphere_faces_window_is_not_answered_by_its_sphere() {
    use geom_core::{Interval, k_stats::detached};
    fn read<T: geom_brep::ScalarLanes + crate::props::AtRestPolicy>(slid: T) -> (bool, usize) {
        let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
        let (body, cap) =
            crate::test_support_fixtures::sphere_cap_framed::<T>(-0.5, frame, Tol::witness());
        let built = super::face_cover_built(&body, cap, band(), true).unwrap();
        assert!(built.on.is_none(), "a window of the sphere");
        // From the rim, at latitude -30°, up along the sphere.
        let up = T::from_f64(-core::f64::consts::FRAC_PI_6) + slid;
        let point = Point3::new(up.cos(), T::zero(), up.sin());
        let (held, log) = detached(|| super::holds_points(&built, &[point], band()));
        assert!(log.recorded().verdicts.is_empty(), "no verdict");
        (held, log.recorded().escalations.len())
    }
    let (zero, far) = (band().zero(), 2.0 * band().escalate());
    assert_eq!(read(0.0_f64), (true, 0), "on the rim");
    assert_eq!(read(far), (false, 0), "past the window");
    let gap = zero + f64::midpoint(zero, band().escalate());
    assert_eq!(read(gap), (true, 1), "past it in the gap");
    let box_ = Interval::from_bounds(0.0, far);
    assert_eq!(read(box_), (true, 1), "from the rim to past the window");
}

/// **A stored vertex past a cone's apex is in the cover built over it**: a
/// frustum is cut off at the feet of the boundary, which holds the vertex, so
/// where the residual speaks for the cone the cover holds the point too. The
/// cap's rim vertex is put as far up the other nappe, and a third as far. Red
/// where the frustum's cover stops at the apex.
#[test]
fn a_vertex_past_a_cones_apex_is_in_the_cover_built_over_it() {
    let (mut body, cap) = crate::test_support_fixtures::cone_cap(0.5, 1.0, Tol::witness());
    let key = body.vertices.keys().next().unwrap();
    let rim = body.vertices[key].point;
    let rim = body.points[rim];
    for part in [1.0, 1.0 / 3.0] {
        let across = Point3::origin() - (rim - Point3::origin()) * part;
        let onto = body.points.insert(across);
        body.vertices[key].point = onto;
        let built = super::face_cover_built(&body, cap, band(), false).unwrap();
        assert!(built.on.is_some(), "a frustum");
        let (near, _) = (built.cover).distance_range(&geom::cover::Site::Point(across));
        assert!(near <= band().zero(), "{part}: {near:e} off its own cover");
    }
}

/// **A cone face with a vertex at its apex is read without its loop's lift**:
/// the vertex alone says the apex may lie outside the hull, and a lift decides
/// every joint of a loop, at the cost of its pcurves. The cap's rim vertex is
/// put at the apex, and all that is asked is whether the vertex is there. Off
/// the apex the lift is read: the rim winds round the apex once, and no hull of
/// it holds the apex either. Red where the lift is read first; the face has one
/// loop, so the row does not say in which order several are read.
#[test]
fn a_cone_face_with_its_vertex_at_the_apex_reads_no_lift() {
    let (mut body, cap) = crate::test_support_fixtures::cone_cap(0.5, 1.0, Tol::witness());
    let cone = body.proven_face(cap).surface().unwrap().clone();
    let read = |body: &crate::Body<f64>| {
        let (may_miss, log) = geom_core::k_stats::detached(|| {
            super::cone_hull_may_miss_apex(body, cap, &cone, band())
        });
        (may_miss, log.recorded().clone())
    };
    let at_the_apex = geom_brep::chart_singularity::ChartSingularityRead::AtVertex.erased();

    let (may_miss, off) = read(&body);
    assert!(may_miss, "the cap's rim winds round its apex once");
    assert!(
        off.verdicts.iter().any(|v| v.predicate != at_the_apex),
        "the fixture: a vertex off the apex leaves the answer to the lift"
    );

    let key = body.vertices.keys().next().unwrap();
    body.vertices[key].point = body.points.insert(Point3::origin());
    let (may_miss, on) = read(&body);
    assert!(may_miss, "a loop through the apex");
    assert!(on.escalations.is_empty());
    assert!(
        on.verdicts.len() == 1 && on.verdicts[0].predicate == at_the_apex,
        "asked of a vertex at the apex: {:?}",
        on.verdicts
    );
}

/// **A point that may stand off a minted face's surface leaves its question
/// on the record**, and the cover is kept: a sphere's, with a stored point in
/// the band's gap off it. Red where the mint lets it go in silence.
#[test]
fn a_minted_faces_open_point_stands() {
    let radius = geom::Radius::fixture(1.0, Tol::witness());
    let frame = geom::Frame::new(Point3::origin(), Vec3::unit_z(), Vec3::unit_x());
    let sphere = geom::Surface::Sphere { frame, radius };
    let gap = f64::midpoint(band().zero(), band().escalate());
    for (off, kept, open) in [(0.0, true, 0), (gap, true, 1), (0.5, false, 0)] {
        let (cover, log) = geom_core::k_stats::detached(|| {
            let point = Point3::new(1.0 + off, 0.0, 0.0);
            super::minted_face_cover(&sphere, &[], &[point], band())
        });
        assert_eq!(cover.is_some(), kept, "{off:e}");
        assert_eq!(log.recorded().escalations.len(), open, "{off:e}");
    }
}

/// **A point its surface's residual reads held is not off a cover that runs
/// past it**, on each kind whose cover is a part of it: drawn points between
/// the ends of a wall and of a frustum, and of a whole sphere and torus (a
/// point past a window is
/// `a_point_slid_past_a_sphere_faces_window_is_not_answered_by_its_sphere`'s), their radii from a hundred escalations to ten metres,
/// moved off along the normal either way, about the band's zero, about its
/// escalation, between them and well past. Off the two edges the residual
/// decides every kind, and on all but the cone, whose cover holds the slab
/// about it, the cover decides too and they agree. Red where either is read in
/// another unit, or to a side alone.
#[test]
fn a_point_its_surfaces_residual_reads_held_is_not_off_a_cover_past_it() {
    use geom::Surface;
    use geom::cover::Cover;
    use geom_core::{Margin, Sign};
    use test_utils::fuzz;

    let (tol, band) = (Tol::witness(), band());
    let (zero, escalate) = (band.zero(), band.escalate());
    let off = [
        0.0,
        0.5 * zero,
        0.999 * zero,
        1.001 * zero,
        0.5 * escalate,
        0.999 * escalate,
        1.001 * escalate,
        3.0 * escalate,
    ];
    let mut rng = fuzz::start("a cover's distance and its surface's residual");
    let (mut decided, mut loose) = ([0_usize; 4], 0_usize);
    for round in 0..400 {
        let r = rng.log_uniform(100.0 * escalate, 10.0);
        let radius = geom::Radius::fixture(r, tol);
        let axis = Vec3::new(rng.range(-1.0, 1.0), rng.range(-1.0, 1.0), 1.5).normalize();
        let across = axis.cross(Vec3::unit_x()).normalize();
        let frame = geom::Frame::new(Point3::origin(), axis, across);
        let third = axis.cross(across);
        let (turn, tilt) = (rng.range(0.0, core::f64::consts::TAU), rng.range(-1.5, 1.5));
        let out = across * turn.cos() + third * turn.sin();
        let at = |along: f64, away: f64| Point3::origin() + axis * along + out * away;
        // Each kind's surface, its cover, and a point of it with its normal.
        let ends = |a: Point3<f64>, b: Point3<f64>| Cover::points(vec![a, b]).unwrap();
        let slope = geom::ConeSlope::fixture(rng.range(0.2, 3.0));
        let (sin, cos) = slope.sin_cos();
        let big = r * rng.range(2.0, 6.0);
        let ring = geom::RingTorus::fixture(big, r, tol);
        let round_way = out * tilt.cos() + axis * tilt.sin();
        let kinds = [
            (
                Surface::Cylinder { frame, radius },
                Cover::wall(&frame, r, &ends(at(-r, r), at(r, r))).unwrap(),
                (at(0.3 * r, r), out),
            ),
            (
                Surface::Cone(geom::Cone::at_apex(frame, slope)),
                Cover::cone(
                    &frame,
                    slope,
                    &ends(at(r * cos, r * sin), at(3.0 * r * cos, 3.0 * r * sin)),
                )
                .unwrap(),
                (at(2.0 * r * cos, 2.0 * r * sin), out * cos - axis * sin),
            ),
            (
                Surface::Sphere { frame, radius },
                Cover::sphere(&frame, r).unwrap(),
                (Point3::origin() + round_way * r, round_way),
            ),
            (
                Surface::Torus { frame, ring },
                Surface::Torus { frame, ring }.cover().unwrap(),
                (at(0.0, big) + round_way * r, round_way),
            ),
        ];
        for (kind, (surface, cover, (on, normal))) in kinds.iter().enumerate() {
            for (e, side) in off.into_iter().flat_map(|e| [(e, 1.0), (e, -1.0)]) {
                let p = *on + *normal * (e * side);
                let read = |way: super::HoldsBy<'_, f64>| {
                    geom_core::k_stats::decide(
                        super::CoverRead::HoldsPoint,
                        Margin::of(way.off(p)),
                        band,
                    )
                    .ok()
                    .map(|sign| sign == Sign::Zero)
                };
                let both = (
                    read(super::HoldsBy::Cover(cover)),
                    read(super::HoldsBy::Surface(surface)),
                );
                let what = format!(
                    "{}, round {round}, kind {kind}, r {r:e}, {e:e} · {side}",
                    fuzz::replay()
                );
                assert_ne!(
                    both,
                    (Some(false), Some(true)),
                    "{what}: held, and off its cover"
                );
                // A frustum's cover holds the slab about it.
                let tight = !matches!(surface, Surface::Cone(_));
                if tight && let (Some(a), Some(b)) = both {
                    assert_eq!(a, b, "{what}: the two decide opposite ways");
                }
                loose += usize::from(!tight && both == (Some(true), Some(false)));
                if e <= 0.5 * zero || e >= 3.0 * escalate {
                    let want = Some(e <= zero);
                    assert_eq!(both.1, want, "{what}: the residual");
                    if tight {
                        assert_eq!(both.0, want, "{what}: the cover");
                    }
                    decided[kind] += 1;
                }
            }
        }
    }
    assert_eq!(decided, [2400; 4]);
    assert!(loose > 0, "a cone's cover holds points off it");
}
