REVIEWER — probe source 2 of 2 (m3's quarter of a parallel), PR 8033.

As run: a test in `mesh`'s integration tree (`crates/mesh/tests/<name>.rs`, mounted in `tests/all.rs`), using only public doors. It PRINTED and asserted nothing; the output on head ffec9dcd47 at ε 1e-9 was, verbatim:

  RV C6 equator: minted true, speed_bound(0,1) = Err(ThroughSingularSet), (0.4,0.6) = Err(ThroughSingularSet)
  RV C6 latitude 45°: minted true, speed_bound(0,1) = Err(ThroughSingularSet), (0.4,0.6) = Err(ThroughSingularSet)

("minted true" is `matches!(image, Pcurve::Projected(_))`.) Source as run, with my session's label renamed and the imports it took from its host file written out:

```rust
use geom_core::spline::KnotVector;
use geom_core::{Point3, Tol, Vec3};

/// The textbook one-span rational quarter of a parallel of the unit
/// sphere (controls `(r, 0, z)`, `(r, r, z)`, `(0, r, z)`, weights
/// `1, 1/√2, 1`), on the equator and at latitude 45°, through the
/// kernel's own door (`geom_brep::chart_pcurve`): what is minted, and what
/// `Pcurve::speed_bound` answers over the whole quarter and over its
/// middle fifth.
#[test]
fn a_rational_quarter_of_a_parallel_and_its_speed_bound() {
    let tol = Tol::witness();
    let sphere = geom::Surface::Sphere {
        frame: geom::Frame::new(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(0.0, 0.0, 1.0),
            Vec3::new(1.0, 0.0, 0.0),
        ),
        radius: geom::Radius::fixture(1.0, tol),
    };
    let band = geom_core::Band::linear(tol).unwrap();
    for (what, z) in [
        ("equator", 0.0f64),
        ("latitude 45°", core::f64::consts::FRAC_1_SQRT_2),
    ] {
        let r = (1.0 - z * z).sqrt();
        let quarter = geom::NurbsCurve3::new(
            KnotVector::clamped(vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 2).unwrap(),
            vec![
                Point3::new(r, 0.0, z),
                Point3::new(r, r, z),
                Point3::new(0.0, r, z),
            ],
            vec![1.0, core::f64::consts::FRAC_1_SQRT_2, 1.0],
        )
        .unwrap();
        match geom_brep::chart_pcurve(
            &geom::Curve3::Nurbs(std::sync::Arc::new(quarter)),
            &sphere,
            band,
        ) {
            Ok(image) => eprintln!(
                "{what}: minted {}, speed_bound(0,1) = {:?}, (0.4,0.6) = {:?}",
                matches!(image, geom_brep::Pcurve::Projected(_)),
                image.speed_bound(0.0, 1.0),
                image.speed_bound(0.4, 0.6)
            ),
            Err(e) => eprintln!(
                "{what}: not minted: {}",
                format!("{e:?}").chars().take(200).collect::<String>()
            ),
        }
    }
}
```

To make it a row, the assertion depends on which way the fix pass goes, and I ran neither form:
- pinning today's answer: `assert_eq!(image.speed_bound(0.0, 1.0), Err(geom_brep::NoSpeedBound::ThroughSingularSet))` for both parallels and both spans (check `NoSpeedBound` is re-exported at the crate root; `chords.rs` names it so);
- or the relation m3 is about: on these two images the bound answers `Ok((su, sv))` with `su ≥ π/2·…` the sampled azimuth speed, which is red today.

What I did and did not show, so the row is not read for more than it holds:
- Why it refuses, by arithmetic: the span's three controls box `[0, r] × [0, r]` in the radial plane, which holds the axis, so `net_levers` reads `rho = 0` whatever the latitude; a sub-span ask reads the same one knot span. The curve itself is `r` from the axis throughout (1 and 0.707).
- The equator fixture is the one the PR's own `chords::tests::a_sphere_arm_row_of_a_spline_carrier_is_admitted_and_a_lines_refuses` builds and admits at `chart_image`; the latitude-45° one is mine.
- The step from this refusal to `SphereTrimShape { ThroughPole }` is read off `chords.rs:641–647` (a `ThroughSingularSet` on a chart with singular rows), not executed: I built no body carrying such an edge, and did not confirm that `step-import` delivers one to a sphere face (it does mint `Curve3::Nurbs` edges, `entities.rs:1371`).
- Run at ε 1e-9 only. Whether `chart_pcurve` still mints these at 1e-12 or 1e-6 is unmeasured; given M1, a row built on it should be read at all three before it is trusted.

Nothing pushed, committed or posted; the checkout is at the bare frozen head. Ending my turn.
