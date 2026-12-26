//! **A section carried on few long spans measures to what one of many
//! short ones does.** A fitted section curve holds a span for every
//! step of its march's own shape and no more, so a volume's reading of
//! the faces it bounds has few pieces, each long: what a piece's own
//! bounds leave out has to fall with the piece, or the reading stops
//! short of the resolution it was asked for. Two poses where it did: at
//! the kernel's budget on a spline wall, whose every piece is charged for
//! the area between its arc and its chord, and at rounding on a cone,
//! whose every piece is charged for its power form's rounding.
//!
//! Each row commits the ε its pose is read at, so it runs under
//! nextest's one process per test.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::{Affine3, Point2, Point3, Tol, Tolerance, Vec3};
use sweep::test_support::{finished, revolved_about_y, stacked_at};
use topo::{AtRestBody, Body, Stop};

/// The run's ε, committed here.
fn at(eps: f64) -> Tol {
    Tolerance::init(Tolerance::with_eps(eps))
        .expect("first commit in this process (nextest runs one test per process)");
    Tol::witness()
}

/// `body` turned by `turns` in order, each an axis and an angle, and moved.
fn placed(
    what: &str,
    body: &Body<f64>,
    turns: &[([f64; 3], f64)],
    by: [f64; 3],
    tol: Tol,
) -> AtRestBody<f64> {
    let turned = turns.iter().fold(
        Affine3::rotation_about_axis(Point3::origin(), Vec3::unit_z(), 0.0),
        |done, &([x, y, z], angle)| {
            let axis = Vec3::new(x, y, z);
            Affine3::rotation_about_axis(Point3::origin(), axis * (1.0 / axis.norm()), angle) * done
        },
    );
    let pose = Affine3::translation(Vec3::new(by[0], by[1], by[2])) * turned;
    let rigid = geom_core::test_support::rigid(&pose, tol);
    let moved = topo::transform_rigid(body, &rigid).expect("a rigid pose");
    finished(what, moved, tol)
}

/// The common part of `a` and `b`: its volume, its half-width, and what
/// stopped the reading asked for a resolution of `meters`.
fn common(a: &AtRestBody<f64>, b: &AtRestBody<f64>, meters: f64, tol: Tol) -> (f64, f64, Stop) {
    let built = topo::intersect(a, b, tol).expect("the pair's common part builds");
    let body = &built.body().expect("the pair meets").body;
    let asked = topo::test_support::resolution(meters);
    let m = topo::mass_properties(body, tol, asked).expect("the common part measures");
    (m.enclosure.volume, m.enclosure.volume_pad, m.stop)
}

/// **A torus grazing a bulged loft's wall**, a tenth of a millimetre from
/// tangent to it: their common part measures to the resolution the
/// suites' numbers are stated at. Red where a lune is charged the box of
/// its control polygon, which is 6/5 of the box of a quintic's arc: the
/// reading stops at the budget, a fifth wider than the resolution.
#[test]
fn a_torus_grazing_a_bulged_lofts_wall_measures_to_its_resolution() {
    let tol = at(1e-9);
    let square = |h: f64| {
        let corners = [(-h, -h), (h, -h), (h, h), (-h, h)].map(|(x, y)| Point2::new(x, y));
        vec![<profile::ProfileLoop<f64> as profile::RawLoop<f64>>::polygon(corners)]
    };
    let sections = [square(1.0), square(1.3), square(1.0)];
    let bulged = sweep::loft_body::<f64>(
        &sections,
        &stacked_at(&[0.0, 0.5, 1.0]),
        &sweep::LoftMatch::InOrder,
        2,
        tol,
    )
    .expect("the bulged loft")
    .body
    .into_body();
    let (ring, tube) = (0.977_955_157, 0.585_582_327);
    let torus = revolved_about_y(
        vec![
            (Point2::new(ring, -tube), 1.0),
            (Point2::new(ring, tube), 1.0),
        ],
        sweep::Revolution::Full,
        tol,
    );
    let bulged = placed(
        "the bulged loft",
        &bulged,
        &[(
            [0.490_968_788_7, -0.460_372_439_9, -0.455_482_336_2],
            1.391_661_768_5,
        )],
        [0.417_841_634_0, 0.166_770_248_7, -0.218_165_196_7],
        tol,
    );
    let torus = placed(
        "the torus",
        &torus,
        &[
            (
                [-0.341_147_775_0, -0.030_819_822_5, 0.347_252_660_5],
                0.509_529_327_0,
            ),
            (
                [0.400_728_515_5, -0.859_460_080_7, 0.317_403_570_4],
                2.253_918_590_0,
            ),
        ],
        [-0.026_352_653_9, -0.630_671_634_1, 0.773_178_778_3],
        tol,
    );
    let (volume, pad, stop) = common(&bulged, &torus, topo::test_support::pinned_len(tol), tol);
    println!("V = {volume} ± {pad:e}, {stop:?}");
    assert_eq!(stop, Stop::Met, "V = {volume} ± {pad:e}");
}

/// **Two unit cones in general pose**: their common part measures to
/// four ε at ε `1e-11`, at the volume a build on ten times the spans has.
/// Red where a power form is taken about its span's end, `3ᵖ` of its row's
/// rounding for `2ᵖ`: the reading stops at its floor, twice as wide as the
/// resolution.
#[test]
fn two_cones_common_part_measures_to_four_epsilon() {
    let tol = at(1e-11);
    let side = vec![
        (Point2::new(0.0, -1.0), 0.0),
        (Point2::new(1.0, -1.0), 0.0),
        (Point2::new(0.0, 1.0), 0.0),
    ];
    let cone = revolved_about_y(side, sweep::Revolution::Full, tol);
    let upright = placed(
        "the upright cone",
        &cone,
        &[([0.0, 1.0, 0.0], core::f64::consts::FRAC_PI_2)],
        [0.0, 1.0, 0.0],
        tol,
    );
    let crossing = placed(
        "the crossing cone",
        &cone,
        &[([-1.0, 1.0, 1.0], 2.0 * core::f64::consts::FRAC_PI_3)],
        [1.3, 0.8, 0.0],
        tol,
    );
    let (volume, pad, stop) = common(&upright, &crossing, 4.0 * tol.eps(), tol);
    println!("V = {volume} ± {pad:e}, {stop:?}");
    assert_eq!(stop, Stop::Met, "V = {volume} ± {pad:e}");
    topo::test_support::assert_volume_near(
        "the common part",
        volume,
        pad,
        7.439_407_052_24e-3,
        1e-13,
    );
}
