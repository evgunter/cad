//! **A rod grazing a bulge of a wall meets it in one closed curve, however
//! thin** (`geom_brep::ssi`'s march, `MarchRead::ClosureReturn`). The march
//! along such a curve passes its seed on the other side, nearer than its own
//! step, before it comes back to it.

#![allow(clippy::unwrap_used)]

use geom::{Frame, NurbsSurface, Radius, Surface};
use geom_brep::ImplicitSection;
use geom_brep::ssi::SsiDomain;
use geom_core::spline::KnotVector;
use geom_core::{Band, Point3, Tol, Vec3};

/// A strip 2 m along `y` and `2/stretch` across, a biquadratic patch over
/// unit knots whose middle control point stands `rise` over the others: its
/// chart is `stretch` times longer one way than the other.
fn strip(stretch: f64, rise: f64) -> NurbsSurface<f64> {
    let control = (0..3u32)
        .flat_map(|i| (0..3u32).map(move |j| (i, j)))
        .map(|(i, j)| {
            let z = if (i, j) == (1, 1) { rise } else { 0.0 };
            Point3::new((1.0 - f64::from(j)) / stretch, f64::from(i) - 1.0, z)
        })
        .collect();
    let knots = || KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap();
    NurbsSurface::new(knots(), knots(), control, vec![1.0; 9]).unwrap()
}

/// **Each grazed strip answers with one closed branch that reaches both ends
/// of the curve.** At `x = 0` the strip is `rise·(1 − y²)/4` high and the
/// rod's underside `depth` below its top, so the curve's ends are at
/// `y = ±2·√(depth/rise)`. The last two poses have no closed curve at 1e-6,
/// and stand down there.
///
/// Red with the march's return read as a sample within a step of its seed:
/// at 1e-6 on the first four poses and at 1e-9 on the last two, by a second
/// branch, which runs round one end of the loop and back over itself.
#[test]
fn a_rod_grazing_a_long_strip_meets_it_in_one_loop() {
    let band = Band::linear(Tol::witness()).unwrap();
    let domain = SsiDomain {
        center: Point3::new(0.0, 0.0, 0.1),
        half_extent: 4.0,
        extent: 1.0,
        floor_scale: 1.0,
    };
    let mut wrong = Vec::new();
    // The strip's stretch and rise, the rod's radius, and its depth in ε.
    for (stretch, rise, r, depth) in [
        (30.0, 0.4, 0.02, 1e4),
        (30.0, 0.1, 0.2, 1e3),
        (30.0, 0.1, 0.2, 1e4),
        (100.0, 0.02, 0.2, 1e3),
        (30.0, 0.02, 0.02, 1e4),
        (100.0, 0.02, 0.2, 1e4),
    ] {
        let end = 2.0 * (depth * band.zero() / rise).sqrt();
        if end >= 1.0 {
            // A coarser ε than the pose is for: the curve runs off the strip.
            eprintln!("stood down, no closed curve: stretch {stretch}, rise {rise}, {depth} ε");
            continue;
        }
        let what = format!("stretch {stretch}, rise {rise}, r {r}, {depth} ε deep");
        let wall = strip(stretch, rise);
        let depth = depth * band.zero();
        let rod = Surface::Cylinder {
            frame: Frame::new(
                Point3::new(0.0, 0.0, 0.25 * rise + r - depth),
                Vec3::unit_y(),
                Vec3::unit_z(),
            ),
            radius: Radius::fixture(r, Tol::witness()),
        };
        let found = match ImplicitSection::of(&rod, &wall, domain, band).and_then(|s| s.all()) {
            Ok(found) => found,
            Err(e) => {
                wrong.push(format!("{what}: {e:?}"));
                continue;
            }
        };
        let reaches: Vec<_> = found
            .branches
            .iter()
            .map(|b| {
                let (t0, t1) = b.locus().span();
                (0..=2_000)
                    .map(|i| {
                        b.locus()
                            .carrier()
                            .eval(t0 + (t1 - t0) * f64::from(i) / 2e3)
                            .y
                    })
                    .fold((0.0, 0.0), |(lo, hi): (f64, f64), y| (lo.min(y), hi.max(y)))
            })
            .collect();
        let near = |y: f64| (y.abs() - end).abs() < 1e-3 * end;
        if !matches!(reaches.as_slice(), &[(lo, hi)] if near(lo) && near(hi)) {
            wrong.push(format!("{what}: ends at ±{end}, branches over {reaches:?}"));
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
