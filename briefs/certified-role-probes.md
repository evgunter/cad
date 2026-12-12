# PR 9016 (certified-role): rows a reviewer wrote that the fix pass can lift

Copied from the review of frozen head `0d8515a5f5f0`. Each is the reviewer's claim until run: green on that head, red under the mutant named beside it.


All three were run on the frozen head (green) and under the mutants named
(red), as in-crate tests of `crates/topo/src` over
`crate::test_support_fixtures::{brick, seamless_drum}`. What ran printed its
stand-downs with `println!` and built the third row's drum through a helper
that also applies a zero translation; the bodies and assertions are these.

```rust
/// **A dual's structural door refuses a needle below its sums' stated
/// rounding as `VolumeSignUnresolved { Scalar }`, with a finite ordered
/// bracket**, and the base scalar decides the same body.
/// Red on: the bound zeroed (M6), `Scalar` reported `Open` (M7).
#[test]
fn a_duals_structural_door_names_the_scalar_limit() {
    let tol = Tol::witness();
    if (tol.eps() - 1e-9).abs() > 1e-15 {
        test_utils::vacuity::stood_down("eps is not 1e-9", "the dual's needle refusal");
        return;
    }
    let w = 10.5 * tol.eps();
    let needle = brick::<geom_core::Dual64>((0.0, 1.0), (0.0, w), (0.0, w), tol);
    let solid = needle.solids().next().unwrap().0;
    let read = crate::validate::validate_geometric_structural(&needle, tol);
    let Err(errors) = read else { panic!("the dual reads the needle: {read:?}") };
    let [crate::ValidationError::VolumeSignUnresolved { solid: s, limit, volume: Some((lo, hi)) }] =
        errors[..]
    else {
        panic!("one unresolved sign with its bracket: {errors:?}")
    };
    assert_eq!(s, solid);
    assert_eq!(limit, crate::props::SignLimit::Scalar, "a dual's limit is the scalar's");
    assert!(lo.is_finite() && hi.is_finite() && lo <= hi, "[{lo:e}, {hi:e}]");
    let plain = brick::<f64>((0.0, 1.0), (0.0, w), (0.0, w), tol);
    assert_eq!(crate::validate::validate_geometric_structural(&plain, tol), Ok(()));
}

/// **The far-anchored slab's role at a dual is its base's**: the stated
/// bound is levered from the face, not from the record's far origin
/// (`[geom-brep.face-anchored.bound]`).
/// Red on: `rounding_bound` reading the stored record (M9).
#[test]
fn a_dual_reads_the_far_anchored_slab() {
    use geom_core::Real as _;
    let tol = Tol::witness();
    if tol.eps() > 1e-9 {
        test_utils::vacuity::stood_down("eps above 1e-9", "the far-anchored slab at a dual");
        return;
    }
    let band = Band::linear(tol).unwrap();
    let d = geom_core::Dual64::from_f64;
    let mut body = brick::<geom_core::Dual64>((0.0, 1e-3), (0.0, 1e-3), (0.0, 1e-7), tol);
    let surfaces: Vec<_> = body.faces().map(|(_, f)| f.surface).collect();
    for key in surfaces {
        let surface = body.surface_mut(key).unwrap();
        let geom::Surface::Plane { frame } = surface.clone() else { panic!("planes") };
        let (origin, normal, u_ref) = (frame.origin(), frame.axis(), frame.u_ref());
        let along = (u_ref + normal.cross(u_ref) * d(0.37)) * d(5e3);
        *surface = geom::Surface::Plane { frame: geom::Frame::new(origin + along, normal, u_ref) };
    }
    for (what, body, want) in [
        ("upright", body.clone(), crate::props::ShellRole::Outer),
        ("inside out", body.revert().unwrap(), crate::props::ShellRole::Void),
    ] {
        let shell = body.shells().next().unwrap().0;
        assert_eq!(shell_volume_role(&body, shell, band, tol, None), Ok(want), "{what}");
    }
}

/// A record for `a-roles-certificate-has-no-body-that-tells-it-from-the-bare-sum`,
/// not a guarantee: at ε 1e-12 a needle cylinder `r = 10.5ε`, `h = 1`, turned
/// off the axes, whose `f64` closed-form sum is `π r² h` to 15 digits and
/// whose interval re-derivation holds zero at ±2.6e-18.
/// Red on: the role taken from the bare sum at a certifying scalar (M2c).
#[test]
fn the_certificate_is_open_where_the_sum_decides() {
    let tol = Tol::witness();
    if (tol.eps() - 1e-12).abs() > 1e-18 {
        test_utils::vacuity::stood_down("eps is not 1e-12", "the tilted needle drum");
        return;
    }
    let band = Band::linear(tol).unwrap();
    let r = 10.5 * tol.eps();
    let turn = geom_core::test_support::rigid(
        &geom_core::Affine3::rotation_about_axis(
            Point3::new(0.0, 0.0, 0.0),
            geom_core::Vec3::new(1.0, 2.0, 3.0),
            0.9,
        ),
        tol,
    );
    let body = crate::transform_rigid(&seamless_drum::<f64>(r, 1.0, tol), &turn).unwrap();
    let shell = body.shells().next().unwrap().0;
    let faces = body.get_shell(shell).map_or(&[][..], |s| &s.faces[..]);
    let sum = SignCertificate::at_round_zero(
        &body, faces, band, tol, None, FaceWalk::Mapped, Budget::KERNEL,
    )
    .unwrap()
    .props()
    .volume;
    let exact = std::f64::consts::PI * r * r;
    assert!(((sum - exact) / exact).abs() < 1e-12, "{sum:e} vs {exact:e}");
    assert!(
        shell_volume_role(&body, shell, band, tol, None).is_err(),
        "the certificate decides it now: re-state this row"
    );
}
```

For m2, the battery's own rows carry the oracle already: `how` is `""` or
`"inside-out "` and a shell is a void of its body where `nested` filed it with
`true`, so each decided role can be held against `Outer` or `Void` in the loop
that prints it.

