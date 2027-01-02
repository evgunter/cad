//! **A corner is cut where nothing is read beside it.** A corner of half
//! a turn or more is cut at a direction the star chooses
//! (`topo::star::place`), and that direction is no geometry: a plane or
//! an edge within the band of it is a clean crossing, and builds.
//!
//! A box cut across by a plane square to its long edges, but for a tilt
//! of a few ε over its width, crosses each at a vertex where the box's
//! face has a straight corner. The direction square to the edge there
//! lies as few ε off the plane, at the face's width.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Arc2, Point2, Point3, Tol, Vec2, Vec3};
use profile::{Profile, ProfileLoop, RawLoop, Segment, SketchPlane};
use sweep::test_support::brick;
use sweep::{ExtrudeSide, Extrusion, Revolution, RevolveAxis, extrude, revolve};
use topo::AtRestBody;

use crate::common::differential::{area, clip_convex, every_op_both_orders};

fn tol() -> Tol {
    Tol::witness()
}

/// The tilts of the plane, in ε over the box's width of 1: under the
/// band, within it at both ends and in the middle, and past it.
const TILTS: [f64; 9] = [-5.0, -1.0, 0.3, 1.0, 2.0, 3.0, 5.0, 9.0, 40.0];

/// The box `[-2, 2] × [-½, ½]²`, long along `x`.
fn beam() -> AtRestBody<f64> {
    finished(brick((-2.0, 2.0), (-0.5, 0.5), (-0.5, 0.5), tol()))
}

/// The box `[0, 4] × [-3, 3]²`, whose face `x = 0` cuts the beam across,
/// turned `k` ε over the beam's width about each axis across it.
fn cutter((k, l): (f64, f64)) -> AtRestBody<f64> {
    let eps = tol().eps();
    let map = Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), k * eps)
        * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_y(), l * eps);
    let body = brick::<f64>((0.0, 4.0), (-3.0, 3.0), (-3.0, 3.0), tol());
    finished(topo::transform_rigid(&body, &geom_core::test_support::rigid(&map, tol())).unwrap())
}

fn finished(body: topo::Body<f64>) -> AtRestBody<f64> {
    sweep::test_support::finished("a box", body, tol())
}

/// Each tilt about one axis across the beam, the other, and both.
fn tilts() -> impl Iterator<Item = (f64, f64)> {
    TILTS
        .into_iter()
        .flat_map(|k| [(k, 0.0), (0.0, k), (k, -0.5 * k)])
}

/// `body` passes tiers 1–3 at volume `want`.
fn assert_volume(what: &str, body: Option<&AtRestBody<f64>>, want: f64) {
    assert_near(what, body, want, 0.0);
}

/// [`assert_volume`], `slack` past the volume's own pad.
fn assert_near(what: &str, body: Option<&AtRestBody<f64>>, want: f64, slack: f64) {
    let body = body.unwrap_or_else(|| panic!("{what}: empty"));
    topo::validate_closed(body).unwrap_or_else(|e| panic!("{what}: tiers 1–2: {e:?}"));
    topo::validate_geometric(body, tol()).unwrap_or_else(|e| panic!("{what}: tier 3: {e:?}"));
    let got = topo::mass_properties(body, tol(), topo::test_support::pinned_resolution(tol()))
        .unwrap_or_else(|e| panic!("{what}: the volume refused {e:?}"))
        .enclosure;
    assert!(
        (got.volume - want).abs() <= got.volume_pad + slack + 1e-12 * want,
        "{what}: volume {:e} against {want:e} (± {:e})",
        got.volume,
        got.volume_pad
    );
}

/// The plane through the beam's middle, tilted, splits it in halves: the
/// tilt's wedges cancel about the middle.
#[test]
fn a_box_splits_across_at_any_small_tilt() {
    let beam = beam();
    let eps = tol().eps();
    for (k, l) in tilts() {
        let what = format!("tilted ({k}, {l}) ε");
        let normal = Vec3::new(1.0, k * eps, -l * eps).normalize();
        let plane = topo::test_support::split_plane(Point3::origin(), normal, tol());
        let got = topo::splitting::split(&beam, &plane, tol())
            .unwrap_or_else(|e| panic!("{what}: the split refused: {e:?}"));
        assert_volume(&format!("{what}, above"), got.above.body(), 2.0);
        assert_volume(&format!("{what}, below"), got.below.body(), 2.0);
    }
}

/// The same cut by a box's face, by every operation in both orders.
#[test]
fn a_box_cuts_a_box_across_at_any_small_tilt() {
    let beam = beam();
    for tilt in tilts() {
        let cutter = cutter(tilt);
        let volumes = (4.0, 4.0 * 36.0, 2.0);
        for (what, got, want) in every_op_both_orders(&beam, &cutter, volumes, tol()) {
            let what = format!("tilted {tilt:?} ε, {what}");
            let got = got.unwrap_or_else(|e| panic!("{what} refused: {e:?}"));
            assert_volume(&what, got.body().map(|b| &b.body), want);
        }
    }
}

/// **A cut a little longer than the band inside the box's end.** The
/// edges from the cut to the end are `k` ε long there, and at that reach
/// no direction half way between them and the plane reads a side.
///
/// Mutant: cutting the corners half way whatever their reach refuses
/// from 11 to 14 ε.
#[test]
fn a_box_cut_a_little_inside_its_end_builds() {
    let beam = beam();
    let eps = tol().eps();
    for k in [11.0, 12.0, 14.0, 15.0, 20.0] {
        let what = format!("{k} ε inside");
        let thin = k * eps;
        let q = Point3::new(2.0 - thin, 0.0, 0.0);
        let plane = topo::test_support::split_plane(q, Vec3::unit_x(), tol());
        let got = topo::splitting::split(&beam, &plane, tol())
            .unwrap_or_else(|e| panic!("{what}: the split refused: {e:?}"));
        assert_near(&format!("{what}, above"), got.above.body(), thin, 1e-15);
        assert_near(
            &format!("{what}, below"),
            got.below.body(),
            4.0 - thin,
            1e-15,
        );
        let end = finished(brick((2.0 - thin, 4.0), (-3.0, 3.0), (-3.0, 3.0), tol()));
        let volumes = (4.0, 36.0 * (2.0 + thin), thin);
        for (op, got, want) in every_op_both_orders(&beam, &end, volumes, tol()) {
            let what = format!("{what}, {op}");
            let got = got.unwrap_or_else(|e| panic!("{what} refused: {e:?}"));
            assert_near(&what, got.body().map(|b| &b.body), want, 1e-15);
        }
    }
}

/// **Two solids' corners at one point, a few ε apart in turn.** A brick
/// of the beam's height has its corner on the beam's edge and is turned
/// about it, into the beam or beside it: their floors lie on one plane,
/// where the beam's corner is straight and the brick's square, and the
/// beam's divider stands beside the brick's edge.
#[test]
fn a_brick_flush_in_a_box_corner_on_its_edge_builds() {
    let beam = beam();
    let eps = tol().eps();
    for (deg, k, common) in [
        (0.0_f64, -12.0, 0.0),
        (0.0, -20.0, 0.0),
        (270.0, 21.0, 1.1),
        (270.0, 25.0, 1.1),
        (270.0, -12.0, 1.1),
        (270.0, -18.0, 1.1),
    ] {
        let map = Affine3::translation(Vec3::new(0.1, 0.5, -0.5))
            * Affine3::rotation_about_axis(
                Point3::origin(),
                Vec3::unit_z(),
                deg.to_radians() + k * eps,
            );
        let body = brick::<f64>((0.0, 1.5), (0.0, 1.1), (0.0, 1.0), tol());
        let turned = finished(
            topo::transform_rigid(&body, &geom_core::test_support::rigid(&map, tol())).unwrap(),
        );
        for (op, got, want) in every_op_both_orders(&beam, &turned, (4.0, 1.65, common), tol()) {
            let what = format!("turned {deg}° and {k} ε, {op}");
            let got = got.unwrap_or_else(|e| panic!("{what} refused: {e:?}"));
            assert_near(&what, got.body().map(|b| &b.body), want, 100.0 * eps);
        }
    }
}

/// **A brick lofted between two rectangles, cut by a box's face beside
/// two opposite corners**, the plane `30 ε` off them. The rectangles are
/// alike about the axis, so the plane through the corners halves it.
#[test]
fn a_box_cuts_a_lofted_brick_beside_its_corners() {
    let rect = |k: f64| -> ProfileLoop<f64> {
        let p = |x: f64, y: f64| Point2::new(k * x, k * y);
        RawLoop::polygon([p(-1.0, -0.7), p(1.0, -0.7), p(1.0, 0.7), p(-1.0, 0.7)])
    };
    let at = |z| SketchPlane::<f64>::xy_at(Point3::new(0.0, 0.0, z));
    let sections = [vec![rect(1.0)], vec![rect(0.8)]];
    let loft = sweep::loft_body(
        &sections,
        &[at(0.0), at(1.0)],
        &sweep::LoftMatch::InOrder,
        1,
        tol(),
    )
    .expect("the frustum lofts")
    .body;
    let volume = 2.8 * (1.0 + 0.8 + 0.64) / 3.0;
    let eps = tol().eps();
    let across = Vec3::new(0.7, -1.0, 0.0).normalize();
    for k in [30.0, -30.0] {
        let map = Affine3::translation(across * (k * eps))
            * Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), (-1.0_f64).atan2(0.7));
        let body = brick::<f64>((0.0, 3.0), (-3.0, 3.0), (-1.0, 2.0), tol());
        let half = finished(
            topo::transform_rigid(&body, &geom_core::test_support::rigid(&map, tol())).unwrap(),
        );
        for (what, got) in [
            ("loft ∖ box", topo::subtract(&loft, &half, tol())),
            ("box ∩ loft", topo::intersect(&half, &loft, tol())),
        ] {
            let what = format!("{k} ε off, {what}");
            let got = got.unwrap_or_else(|e| panic!("{what} refused: {e:?}"));
            assert_near(
                &what,
                got.body().map(|b| &b.body),
                0.5 * volume,
                200.0 * eps,
            );
        }
    }
}

/// A rod of radius 1 about `z` over `z ∈ [0, h]`, its wall one face with
/// one seam, through `(1, 0)`.
fn rod(h: f64) -> AtRestBody<f64> {
    let circle = RawLoop::new([(
        Point2::new(1.0, 0.0),
        Segment::Arc(Arc2 {
            centre: Point2::new(0.0, 0.0),
            radius: 1.0,
            sweep: core::f64::consts::TAU,
        }),
    )]);
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![circle])
        .validate(tol())
        .unwrap();
    let depth = Extrusion::straight(h, ExtrudeSide::Along);
    finished(extrude(&profile, depth, tol()).unwrap().body.into_body())
}

/// **A cap cut along a diameter, off a vertex by less than the band.**
/// The plane leans across the rod's seam vertex, and its trace on the
/// cap ends at a vertex inserted across from the seam's, where the cap's
/// corner is straight and square to the trace. The piece under the
/// plane is a hoof of `⅔·h` at the lean `h`.
#[test]
fn a_cap_cut_along_its_diameter_splits() {
    let rod = rod(4.0);
    let eps = tol().eps();
    for h in [0.8, 1.2] {
        for off in [-0.6, 0.0, 0.6] {
            let what = format!("leaning {h}, {off} ε off the vertex");
            let normal = Vec3::new(0.0, h, 1.0).normalize();
            let q = Point3::new(1.0, 0.0, 0.0) + normal * (off * eps);
            let plane = topo::test_support::split_plane(q, normal, tol());
            let got = topo::splitting::split(&rod, &plane, tol())
                .unwrap_or_else(|e| panic!("{what}: the split refused: {e:?}"));
            let hoof = 2.0 / 3.0 * h;
            let volume = 4.0 * core::f64::consts::PI;
            let slack = 4.0 * eps;
            assert_near(&format!("{what}, below"), got.below.body(), hoof, slack);
            assert_near(
                &format!("{what}, above"),
                got.above.body(),
                volume - hoof,
                slack,
            );
        }
    }
}

/// **A box's face across a rod, off square by a few ε**, by every
/// operation in both orders: the rod's wall has a straight corner where
/// its seam meets the face, and square to the seam there lies along it.
#[test]
fn a_box_cuts_a_rod_across_at_any_small_tilt() {
    let rod = rod(1.0);
    let eps = tol().eps();
    let half = 0.5 * core::f64::consts::PI;
    let big = 36.0 * 1.5;
    for k in [3.0, 9.5, 15.0, 20.0, 40.0, 60.0, 80.0, 120.0] {
        let at = Point3::new(0.0, 0.0, 0.5);
        let map = Affine3::rotation_about_axis(at, Vec3::unit_y(), k * eps);
        let body = brick::<f64>((-3.0, 3.0), (-3.0, 3.0), (-1.0, 0.5), tol());
        let cutter = finished(
            topo::transform_rigid(&body, &geom_core::test_support::rigid(&map, tol())).unwrap(),
        );
        for (what, got, want) in every_op_both_orders(&rod, &cutter, (2.0 * half, big, half), tol())
        {
            let what = format!("turned {k} ε, {what}");
            let got = got.unwrap_or_else(|e| panic!("{what} refused: {e:?}"));
            assert_volume(&what, got.body().map(|b| &b.body), want);
        }
    }
}

/// **Three quarters of a cone cut in two through its apex.** The fan of
/// rulings there is wider than a half turn, and its middle ruling lies
/// `k` ε off the plane: the plane through the axis and that ruling, turned
/// about the axis. The plane's extremal rulings stand an eighth of a turn
/// from the fan's edges, clear of them.
#[test]
fn a_wide_cones_fan_splits_along_its_middle() {
    let eps = tol().eps();
    let cone = finished(cone(1.5 * core::f64::consts::PI));
    let apex = Point3::new(0.0, 1.0, 0.0);
    let half = core::f64::consts::PI / 8.0;
    for k in TILTS {
        let what = format!("turned {k} ε");
        let middle = 0.75 * core::f64::consts::PI + k * eps;
        let normal = Vec3::new(middle.sin(), 0.0, middle.cos());
        let plane = topo::test_support::split_plane(apex, normal, tol());
        let got = topo::splitting::split(&cone, &plane, tol())
            .unwrap_or_else(|e| panic!("{what}: the split refused: {e:?}"));
        let slack = 100.0 * eps;
        assert_near(&format!("{what}, above"), got.above.body(), half, slack);
        assert_near(&format!("{what}, below"), got.below.body(), half, slack);
    }
}

/// The cone of base radius 1 in `y = 0` and apex `(0, 1, 0)`, turned
/// `sweep` about `y` from `+x` toward `−z`.
fn cone(sweep: f64) -> topo::Body<f64> {
    let p = |x: f64, y: f64| Point2::new(x, y);
    let outline = RawLoop::polygon([p(0.0, 0.0), p(1.0, 0.0), p(0.0, 1.0)]);
    let profile = Profile::new(SketchPlane::<f64>::xy(), vec![outline])
        .validate(tol())
        .unwrap();
    let axis = RevolveAxis {
        origin: Point2::new(0.0, 0.0),
        dir: Vec2::new(0.0, 1.0),
    };
    let body = revolve(&profile, axis, Revolution::Partial(sweep), tol()).unwrap();
    body.body.into_body()
}

/// Whether ε is so small that doubles round a unit-sized pose by a share
/// of it.
fn at_the_least_eps() -> bool {
    tol().eps() < 1e-11
}

/// The polygon's prism over `z`.
fn prism(polygon: &[(f64, f64)], z: (f64, f64)) -> AtRestBody<f64> {
    let points = polygon.iter().map(|&(x, y)| Point2::new(x, y));
    let profile = Profile::new(
        SketchPlane::<f64>::xy_at(Point3::new(0.0, 0.0, z.0)),
        vec![RawLoop::polygon(points)],
    )
    .validate(tol())
    .unwrap();
    let depth = Extrusion::straight(z.1 - z.0, ExtrudeSide::Along);
    finished(extrude(&profile, depth, tol()).unwrap().body.into_body())
}

/// The rectangle `[0, w] × [0, h]` turned `deg`° and `k` ε about its corner,
/// which stands at `at`.
fn turned(at: (f64, f64), (w, h): (f64, f64), deg: f64, k: i32) -> Vec<(f64, f64)> {
    let (sin, cos) = (deg.to_radians() + f64::from(k) * tol().eps()).sin_cos();
    [(0.0, 0.0), (w, 0.0), (w, h), (0.0, h)]
        .map(|(x, y)| (at.0 + cos * x - sin * y, at.1 + sin * x + cos * y))
        .to_vec()
}

/// Every operation on the prisms of `a` over `[0, 1]` and of the convex `b`
/// over `z`, in both orders, builds its volume. `refused` is the one that
/// does not, if any.
///
/// At the least ε a turned wall's own points are rounded by a share of the
/// band, and a pierce of one may refuse as a curved face's
/// (`work/green/a-vertex-read-again-row-refuses-curved-pierce-unsupported-at-1e-12.md`).
fn assert_all_build(
    what: &str,
    a: &[(f64, f64)],
    (b, z): (&[(f64, f64)], (f64, f64)),
    refused: Option<&str>,
) {
    let common = area(&clip_convex(a, b)) * (z.1.min(1.0) - z.0.max(0.0));
    let volumes = (area(a), area(b) * (z.1 - z.0), common);
    let mut built = 0;
    for (op, got, want) in every_op_both_orders(&prism(a, (0.0, 1.0)), &prism(b, z), volumes, tol())
    {
        let what = format!("{what}, {op}");
        if refused == Some(op) {
            assert!(
                matches!(got, Err(topo::BooleanError::CoincidentWedges { .. })),
                "{what}: {got:?}"
            );
            continue;
        }
        let got = match got {
            Err(topo::BooleanError::CurvedPierceUnsupported { .. }) if at_the_least_eps() => {
                continue;
            }
            got => got.unwrap_or_else(|e| panic!("{what} refused: {e:?}")),
        };
        let slack = 0.1 * tol().eps();
        match got.body() {
            None if want < slack => {}
            body => assert_near(&what, body.map(|b| &b.body), want, slack),
        }
        built += 1;
    }
    assert!(built > 0, "{what}: some operation builds at every ε");
}

const ELL: [(f64, f64); 6] = [
    (0.0, 0.0),
    (2.0, 0.0),
    (2.0, 1.0),
    (1.0, 1.0),
    (1.0, 2.0),
    (0.0, 2.0),
];

/// **An L with a brick at its reflex corner, square to it but for `k` ε.**
/// The two share their floors and tops, where both have straight corners `k`
/// ε off each other, and the join leaves an edge about `k` ε long beside the
/// dropped piece's middle.
///
/// The turns left out refuse in both operand orders, the operands being in
/// band of each other: an edge at a shared vertex ends within ten ε of the
/// other's wall. The shortest there is 0.4 long, which clears it from 25 ε.
///
/// `A ∖ B` refuses where the brick stands in the L but for a sliver, whose
/// two walls meet the brick's along one line (`BooleanError::CoincidentWedges`).
#[test]
fn an_l_and_a_brick_at_its_reflex_corner_build_a_few_eps_off_square() {
    const NOT: Option<&str> = Some("A ∖ B");
    for (deg, ks, refused) in [
        (0.0, -80..=-22, None),
        (0.0, 25..=80, None),
        (90.0, -80..=-22, None),
        (90.0, 18..=80, NOT),
        (180.0, -80..=-18, NOT),
        (180.0, 18..=80, NOT),
        (270.0, -80..=-18, NOT),
        (270.0, 25..=80, None),
    ] {
        for k in ks {
            let brick = turned((1.0, 1.0), (0.7, 0.6), deg, k);
            let what = format!("turned {deg}° and {k} ε");
            assert_all_build(&what, &ELL, (&brick, (0.0, 1.0)), refused);
        }
    }
}

/// **Two beams, one turned `k` ε**: about their middle, and about an edge
/// that they share, the turned one standing past the other above and
/// below. Its end face there crosses the other's within `4k` ε of the
/// vertex that the two walls leave. To 20 ε, left out, the end faces' corners
/// lie within ten ε of each other's walls.
///
/// Mutant: calling a divider in doubt for being a tie at one reach and clear
/// at another refuses every one about the edge, on two end faces that
/// overlap.
#[test]
fn two_beams_a_few_eps_apart_in_turn_build() {
    let middle: Vec<_> = [(-2.0, -0.5), (2.0, -0.5), (2.0, 0.5), (-2.0, 0.5)].into();
    let edge: Vec<_> = middle.iter().map(|(x, y)| (x + 2.0, y + 0.5)).collect();
    for k in (-80..=-22).chain(22..=80) {
        let (sin, cos) = (f64::from(k) * tol().eps()).sin_cos();
        let turn = |p: &Vec<(f64, f64)>| -> Vec<_> {
            let turn = |&(x, y): &(f64, f64)| (cos * x - sin * y, sin * x + cos * y);
            p.iter().map(turn).collect()
        };
        let what = format!("turned {k} ε about");
        let (flush, tall) = ((0.0, 1.0), (-0.5, 1.5));
        assert_all_build(
            &format!("{what} the middle"),
            &middle,
            (&turn(&middle), flush),
            None,
        );
        assert_all_build(
            &format!("{what} an edge"),
            &edge,
            (&turn(&edge), tall),
            None,
        );
    }
}

/// **A brick flush in a beam, its corner on the beam's edge**, dense about
/// where the dropped piece's middle would read in band. At 20 ε the brick's
/// wall stands ten off the beam's corner, which is the band's own end. Nearer
/// than 14 ε, left out, the two solids are in band of each other, and both
/// operand orders refuse.
#[test]
fn a_brick_flush_in_a_beam_builds_at_every_eps_off_square() {
    let beam = [(-2.0, -0.5), (2.0, -0.5), (2.0, 0.5), (-2.0, 0.5)];
    for k in (-80..=-21).chain(-19..=-14).chain(14..=19).chain(21..=80) {
        let brick = turned((0.1, 0.5), (1.5, 1.1), 270.0, k);
        let what = format!("turned 270° and {k} ε");
        assert_all_build(&what, &beam, (&brick, (0.0, 1.0)), None);
    }
}

/// Whether `e` is the join's refusal of a section loop it could not tell
/// the inside of.
fn undecided_loop(e: &topo::BooleanError) -> bool {
    matches!(e, topo::BooleanError::Join(j)
        if matches!(j.error(), topo::JoinError::SectionLoopUndecided { .. }))
}

/// **The L's union with the brick, cut by the L again**, is the L: the
/// union's top has an edge `k` ε long beside the L's straight corner.
///
/// Mutant: as [`two_beams_a_few_eps_apart_in_turn_build`]'s, which refuses
/// from 34 ε; cutting a doubted corner without the others in its plane,
/// which refuses about 30 ε; and doubting no cut for standing beside
/// another corner's, which refuses from −28 to −22 ε.
///
/// At ε 1.37e-12 one turn of the 45, 270° and 25 ε, leaves a loop undecided
/// (`work/sectarms/an-l-and-bricks-union-met-with-the-l-leaves-a-loop-undecided-at-the-least-eps.md`),
/// and is passed over.
#[test]
fn the_union_of_an_l_and_a_brick_meets_the_l_in_the_l() {
    let ell = prism(&ELL, (0.0, 1.0));
    let (mut built, mut passed_over) = (0, Vec::new());
    for (deg, ks) in [(270.0, 25..=45), (90.0, -45..=-22)] {
        for k in ks {
            let what = format!("turned {deg}° and {k} ε");
            let brick = prism(&turned((1.0, 1.0), (0.7, 0.6), deg, k), (0.0, 1.0));
            let union = topo::union(&ell, &brick, tol())
                .unwrap_or_else(|e| panic!("{what}: the union refused: {e:?}"));
            let union = &union.body().unwrap().body;
            let got = match topo::intersect(union, &ell, tol()) {
                Err(e) if at_the_least_eps() && undecided_loop(&e) => {
                    passed_over.push(k);
                    continue;
                }
                got => got.unwrap_or_else(|e| panic!("{what}: the L's part refused: {e:?}")),
            };
            assert_near(&what, got.body().map(|b| &b.body), 3.0, 0.1 * tol().eps());
            built += 1;
        }
    }
    println!("{built} turns build, passed over: {passed_over:?}");
    assert!(built > 0, "some turn builds at every ε");
}
