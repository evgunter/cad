//! **A pinned loft's curved wall, cut across its rim or holding a hole,
//! holds a volume worked out apart from the kernel.** A pinned polygon's
//! walls are flat, and a flat wall's volume says nothing of which part of
//! the chart is measured where the flux is read from a point of its plane;
//! a round one's does. The section is a unit circle through the pinned
//! corner, lofted straight to its image turned about its tangent there.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use core::f64::consts::{FRAC_1_SQRT_2, PI, SQRT_2};
use geom_core::{Affine3, Point2, Tol};
use sweep::test_support::{brick, finished, rigid_places, turn_about};
use topo::AtRestBody;

/// The angle between the two sections.
const ANGLE: f64 = 0.6;

/// How far the wall leans back in `x` and in `y` per unit of height. The
/// loft's point over `(a, b)` of the disc at `v` is `(a − vDs, b − vDs,
/// vEs)`, `s = a + b`, `D = (1 − cos θ)/2` and `E = sin θ/√2` (Rodrigues
/// about `(1, −1, 0)/√2`), so its wall is the disc's circle run along
/// `(−D/E, −D/E, 1)`.
fn lean() -> f64 {
    let (sin, cos) = ANGLE.sin_cos();
    (1.0 - cos) / 2.0 / (sin * FRAC_1_SQRT_2)
}

/// The volume of the loft before the plane `y = inner`, over `x × z`: the
/// wall's low side stands at `y = h − √(1 − (x + kz − h)²) − kz`, `h` the
/// centre's coordinates and `k` the lean. Four-point Gauss each way.
fn inside(x: (f64, f64), inner: f64, z: (f64, f64)) -> f64 {
    const GAUSS: [(f64, f64); 4] = [
        (-0.861_136_311_594_052_6, 0.347_854_845_137_453_8),
        (-0.339_981_043_584_856_3, 0.652_145_154_862_546_1),
        (0.339_981_043_584_856_3, 0.652_145_154_862_546_1),
        (0.861_136_311_594_052_6, 0.347_854_845_137_453_8),
    ];
    let over = |(a, b): (f64, f64)| {
        GAUSS.map(|(t, w)| (0.5 * (a + b) + 0.5 * (b - a) * t, 0.5 * (b - a) * w))
    };
    let (h, k) = (FRAC_1_SQRT_2, lean());
    let mut sum = 0.0;
    for (x, wx) in over(x) {
        for (z, wz) in over(z) {
            let across = x + k * z - h;
            sum += wx * wz * (inner - (h - (1.0 - across * across).sqrt() - k * z));
        }
    }
    sum
}

/// **A notch across the wall's bottom rim, and a window in the wall**, each
/// taken out of the loft. The loft holds `E·∫(a + b)` over the disc,
/// `π·sin θ`.
///
/// Red against: the step along the collapsed side read as one vertex,
/// walked against its way or left out, and the chart's region beyond it
/// measured in the wall's place.
#[test]
fn a_notch_and_a_window_in_a_round_pinned_wall_hold_their_volumes() {
    let tol = Tol::witness();
    let circle = vec![profile::test_support::bulge_loop(vec![
        (Point2::new(0.0, 0.0), 1.0),
        (Point2::new(SQRT_2, SQRT_2), 1.0),
    ])];
    let turned = turn_about([0.0; 3], [1.0, -1.0, 0.0], ANGLE);
    let loft: AtRestBody<f64> = sweep::loft_body::<f64>(
        &[circle.clone(), circle],
        &rigid_places(&[Affine3::identity(), turned], tol),
        &sweep::LoftMatch::InOrder,
        1,
        tol,
    )
    .expect("the loft builds")
    .body;
    for (what, x, z) in [
        ("the notch", (0.5, 0.9), (-0.5, 0.08)),
        ("the window", (0.6, 0.8), (0.07, 0.13)),
    ] {
        let tool = finished(what, brick::<f64>(x, (-0.8, 0.2), z, tol), tol);
        let run = topo::subtract(&loft, &tool, tol)
            .unwrap_or_else(|e| panic!("the loft less {what} builds: {e:?}"));
        let body = &run.body().expect("never empty").body;
        let got = topo::mass_properties(body, tol, topo::test_support::pinned_resolution(tol))
            .expect("the body measures")
            .met()
            .unwrap_or_else(|e| panic!("the loft less {what}: the measure settles: {e:?}"));
        let want = PI * ANGLE.sin() - inside(x, 0.2, (f64::max(z.0, 0.0), z.1));
        assert!(
            (got.volume - want).abs() <= got.volume_pad + 1e-9,
            "the loft less {what}: {} ± {:e} against {want}",
            got.volume,
            got.volume_pad
        );
    }
}
