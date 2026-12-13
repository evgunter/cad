//! R1 adversarial review probes for the #284 boundary-anchored Newell
//! chart frame (PR #301). Each probe constructs a planar boundary
//! adversarial to the stated convention (anchor = first walk point,
//! Newell normal, u toward farthest point) and demands the documented
//! contract: tessellate, or refuse TYPED (`TessellateError`) — never a
//! panic, never a silently wrong mesh.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom_core::Tol;
use geom_core::{Point2, Point3, RigidMotion, Vec3};
use mesh::tessellate;
use mesh::validate::{check_mesh, signed_volume, triangle_count};
use profile::RawLoop;
use profile::{Profile, ProfileLoop, SketchPlane, ValidatedProfile};
use sweep::ExtrudeSide;
use sweep::test_support::{corners, prism, prism_on, sketch_from_axes};
use sweep::{Extrusion, extrude};

fn lp(poly: &[(f64, f64)]) -> ProfileLoop<f64> {
    ProfileLoop::polygon(
        poly.iter()
            .map(|&(x, y)| Point2::new(x, y))
            .collect::<Vec<_>>(),
    )
}

fn validated(plane: SketchPlane<f64>, loops: Vec<ProfileLoop<f64>>) -> ValidatedProfile<f64> {
    Profile::new(plane, loops)
        .validate(Tol::witness())
        .expect("profile validation")
}

fn dump(m: &mesh::Mesh) -> String {
    let mut s = String::new();
    for p in &m.positions {
        s.push_str(&format!(
            "{:016x}{:016x}{:016x}",
            p.x.to_bits(),
            p.y.to_bits(),
            p.z.to_bits()
        ));
    }
    for patch in &m.patches {
        for t in &patch.triangles {
            s.push_str(&format!("{};{};{}|", t[0], t[1], t[2]));
        }
    }
    s
}

/// Tessellate-or-typed: the only two acceptable outcomes. Returns the
/// mesh when it tessellates so callers can pile on oracles.
fn tessellate_or_typed(
    body: &topo::AtRestBody<f64>,
    delta: f64,
    label: &str,
) -> Option<mesh::Mesh> {
    match tessellate(body, delta, Tol::witness()) {
        Ok(m) => {
            assert_eq!(check_mesh(&m), Ok(()), "{label}: mesh not watertight");
            assert!(signed_volume(&m) > 0.0, "{label}: non-positive volume");
            Some(m)
        }
        Err(e) => {
            // Typed refusal: acceptable by contract; record which.
            eprintln!("{label}: typed refusal {e:?}");
            None
        }
    }
}

/// (a) First input point nearly coincident with the antipode of the
/// farthest point: a near-regular polygon walked from one end, with
/// the far vertex almost diametrically opposite the anchor. u's
/// pre-normalization length is ~ the diameter — must be fine.
#[test]
fn probe_a_anchor_antipodal_to_far() {
    let n = 17usize;
    let poly: Vec<(f64, f64)> = (0..n)
        .map(|i| {
            #[allow(clippy::cast_precision_loss)]
            let t = std::f64::consts::PI * (2.0 * i as f64 / n as f64 + 1.0);
            (t.cos(), t.sin())
        })
        .collect();
    let body = prism(corners(&poly), 1.0, Tol::witness());
    let m = tessellate_or_typed(
        &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
        1e-2,
        "antipodal",
    )
    .expect("must tessellate");
    // Area of the regular 17-gon: n/2 sin(2pi/n); volume = area * 1.
    #[allow(clippy::cast_precision_loss)]
    let area = n as f64 / 2.0 * (2.0 * std::f64::consts::PI / n as f64).sin();
    assert!((signed_volume(&m) - area).abs() < 1e-9);
}

/// (b) Farthest-point near-tie: anchor at the center of one edge of a
/// rectangle so the two opposite corners are EXACTLY equidistant
/// (strict > keeps the first in walk order) — plus a 1-ulp-perturbed
/// variant. Both must be deterministic run-to-run (byte-identical).
#[test]
fn probe_b_far_tie_determinism() {
    // First point (0,0); corners (1,2) and (-1,2) both at d^2 = 5.
    let tie = [(0.0, 0.0), (1.0, 0.0), (1.0, 2.0), (-1.0, 2.0), (-1.0, 0.0)];
    // 1-ulp nudge on the SECOND candidate: the pick must flip to
    // whichever is strictly larger, deterministically.
    let nudged = [
        (0.0, 0.0),
        (1.0, 0.0),
        (1.0, 2.0),
        (-1.0, f64::from_bits(2.0f64.to_bits() + 1)),
        (-1.0, 0.0),
    ];
    for (label, poly) in [("tie", &tie[..]), ("nudged", &nudged[..])] {
        let body = prism(corners(poly), 1.0, Tol::witness());
        let m1 = tessellate_or_typed(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            1e-2,
            label,
        )
        .expect("must tessellate");
        let m2 = tessellate(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            1e-2,
            Tol::witness(),
        )
        .unwrap();
        assert_eq!(dump(&m1), dump(&m2), "{label}: rebuild not byte-identical");
        assert!((signed_volume(&m1) - 4.0).abs() < 1e-6, "{label}");
    }
}

/// (c) Needle slivers: extent ratios 1e3..1e9 (long axis huge, short
/// axis 1). Profile validation refuses the extreme ratios upstream
/// (typed `DegenerateSegment` — the public path bounds the ratio);
/// whatever validation admits must tessellate watertight with the
/// exact prism volume or refuse typed.
#[test]
fn probe_c_needle_extent_ratio() {
    for (label, len) in [
        ("long-5e2", 5.0e2),
        ("long-1e3", 1.0e3),
        ("long-1e6", 1.0e6),
        ("long-1e9", 1.0e9),
    ] {
        let poly = [(0.0, 0.0), (len, 0.0), (len, 1.0), (0.0, 1.0)];
        // Not [`prism_on`]: this row's subject is the TYPED refusal, and a
        // fixture that panics on one cannot report it. The construction is
        // that door's, spelled out because the `Result` is the measurement.
        let profile = Profile::new(SketchPlane::xy(), vec![lp(&poly)]);
        let Ok(vp) = profile.validate(Tol::witness()) else {
            eprintln!("{label}: profile validation refuses (typed, upstream)");
            continue;
        };
        let body = match extrude(
            &vp,
            Extrusion::Distance {
                depth: 1.0,
                side: ExtrudeSide::Along,
            },
            Tol::witness(),
        ) {
            Ok(built) => built.body,
            // A needle reaching past the 1 km session box is refused
            // there, typed (D4 ¶4).
            Err(e) if format!("{e:?}").contains("OutsideSessionBox") => {
                assert!(len >= 1e3, "{label}: refused by the box in it: {e:?}");
                eprintln!("{label}: refused typed by the session box");
                continue;
            }
            Err(e) => panic!("{label}: extrude: {e:?}"),
        };
        if let Some(m) = tessellate_or_typed(&body, 1e-2, label) {
            let v = signed_volume(&m);
            assert!(((v - len) / len).abs() < 1e-9, "{label}: volume {v}");
        }
    }
}

/// (d) Huge ambient coordinates (1e8 m offset on all axes), tiny face
/// (1e-3): the body lies past the 1 km session box, so the extrude
/// refuses it, typed, and no mesh is made (D4 ¶4): at the finished-body
/// gate at ε = 1e-6, and at certification's residual first at 1e-9 and
/// 1e-12 (the assertion below says why). No door builds a body at that offset any more, so the fold's
/// cancellation there is not reached through one: the huge-offset row of
/// `issue303_signed_volume_recentring.rs` meets the same refusal and
/// stands down typed.
#[test]
fn probe_d_huge_offset_tiny_face() {
    let plane = SketchPlane::from_frame(RigidMotion::axes_xy(Point3::new(1.0e8, 1.0e8, 1.0e8)));
    let poly = [(0.0, 0.0), (1.0e-3, 0.0), (1.0e-3, 1.0e-3), (0.0, 1.0e-3)];
    let vp = Profile::new(plane, vec![lp(&poly)])
        .validate(Tol::witness())
        .expect("a valid square");
    let got = extrude(
        &vp,
        Extrusion::Distance {
            depth: 1.0e-3,
            side: ExtrudeSide::Along,
        },
        Tol::witness(),
    );
    // Past the session box, the body refuses: at the box gate, or first at
    // an edge certificate's residual. At 1e8 m one ulp (1.49e-8) is past the
    // ε band at 1e-9 and 1e-12, so no two spellings of a point hold within
    // ε there and certification's `MappedSource` residual (sample 4,
    // 1.49e-8) refuses first; at 1e-6 the ulp is inside the band and the
    // box gate refuses (`work/oneround/a-body-past-the-session-box-refuses-at-certifications-residual-first-by-its-spelling.md`).
    let at_box = geom_core::Tol::witness().eps() == 1e-6;
    assert!(
        matches!(&got, Err(e) if {
            let e = format!("{e:?}");
            if at_box {
                e.contains("OutsideSessionBox")
            } else {
                e.contains("ResidualExceeded") && e.contains("MappedSource") && e.contains("sample: 4")
            }
        }),
        "huge-offset: past the session box, the body refuses, at the box gate at 1e-6 and at \
         certification's MappedSource residual at 1e-9 and 1e-12: {got:?}"
    );
}

/// (e) The original failure class, synthesized fresh: a skewed sketch
/// frame injects noise-scale out-of-plane components (z = x·nu) into
/// the boundary positions of an axis-aligned-ish rectangle, at noise
/// scales riding from 1e-30 down to 1e-60 (below, at, and above
/// spade's MIN_ALLOWED_VALUE = 2^-142 ~ 1.79e-43). Every scale must
/// tessellate or refuse typed; a panic is a finding.
#[test]
fn probe_e_noise_scale_sweep() {
    for exp in [-15i32, -20, -22, -30, -40, -43, -45, -50, -60] {
        let nu = 10.0f64.powi(exp);
        let plane = sketch_from_axes(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, nu),
            Vec3::new(0.0, 1.0, 0.0),
            Tol::witness(),
        );
        let poly = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)];
        let body = prism_on(plane, corners(&poly), 1.0, Tol::witness());
        let label = format!("noise-1e{exp}");
        if let Some(m) = tessellate_or_typed(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            1e-2,
            &label,
        ) {
            let v = signed_volume(&m);
            assert!((v - 2.0).abs() < 1e-9, "{label}: volume {v}");
        }
    }
}

/// (e-closed) The position-noise class, formerly PINNED REFUSING (R1
/// MAJOR-1 of PR #301) and now closed. Mechanism, unchanged and
/// stated as the invariant: with off-plane noise ν on the boundary
/// POSITIONS themselves (z = x·ν — no exactly-equal input column) the
/// far point's own v-coordinate is an engineered exact-zero, `u`
/// being that point's own rejection from the normal. What changed is
/// that the projection now WRITES that coordinate as 0.0 instead of
/// reading its ~ν² float residue back off the dot product, so the
/// residue no longer lands in spade's forbidden (0, 2⁻¹⁴²) band and
/// the whole band tessellates. This row keeps the band it used to pin
/// refusing, asserting the closure across it; the mechanism, the
/// siting argument against blanket snapping, and the Klein consumer
/// that made the case non-synthetic are in `mesh::planar`'s module
/// docs and in `tests/issue555_subfloor_cap.rs`.
#[test]
fn position_noise_subfloor_class_is_closed() {
    let body_at = |nu: f64| {
        let plane = sketch_from_axes(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, nu),
            Vec3::new(0.0, 1.0, 0.0),
            Tol::witness(),
        );
        let poly = [(0.0, 0.0), (2.0, 0.0), (2.0, 1.0), (0.0, 1.0)];
        prism_on(plane, corners(&poly), 1.0, Tol::witness())
    };
    // The former refusal band (~ν² sub-floor) AND the scales that
    // always cleared the floor: one contract across both now.
    for exp in [-15i32, -20, -30, -45, -60] {
        let label = format!("noise-1e{exp}");
        let m = tessellate(
            &topo::test_support::finished(
                "the body",
                body_at(10.0f64.powi(exp)),
                geom_core::Tol::witness(),
            ),
            1e-2,
            Tol::witness(),
        )
        .unwrap_or_else(|e| panic!("{label}: closed class refused {e:?}"));
        assert_eq!(check_mesh(&m), Ok(()), "{label}: not watertight");
        assert!(triangle_count(&m) > 0, "{label}: empty mesh");
        let v = signed_volume(&m);
        assert!((v - 2.0).abs() < 1e-9, "{label}: volume {v}");
    }
}

/// (e') The cancellation corner the module docs' argument does not
/// literally cover: a boundary point ON the anchor->far diagonal (its
/// exact v-coordinate is 0) while the noise column rides at 1e-50.
/// If the real-sized products cancel exactly, the surviving term is
/// ~1e-100 — sub-floor nonzero. Contract: tessellate or typed.
#[test]
fn probe_e2_collinear_midpoint_on_diagonal() {
    for exp in [-33i32, -45, -50, -60] {
        let nu = 10.0f64.powi(exp);
        let plane = sketch_from_axes(
            Point3::new(0.0, 0.0, 0.0),
            Vec3::new(1.0, 0.0, nu),
            Vec3::new(0.0, 1.0, 0.0),
            Tol::witness(),
        );
        // (1, 0.5) sits exactly on the segment (0,0)->(2,1) = far.
        let poly = [
            (0.0, 0.0),
            (2.0, 0.0),
            (2.0, 1.0),
            (1.0, 0.5),
            (0.0, 1.0),
            (0.0, 0.5),
        ];
        let body = prism_on(plane, corners(&poly), 1.0, Tol::witness());
        let label = format!("collinear-1e{exp}");
        if let Some(m) = tessellate_or_typed(
            &topo::test_support::finished("the body", body.clone(), geom_core::Tol::witness()),
            1e-2,
            &label,
        ) {
            // Area: shoelace of the hexagon = 1.5.
            let v = signed_volume(&m);
            assert!((v - 1.5).abs() < 1e-9, "{label}: volume {v}");
        }
    }
}

/// Seam-slit prerequisite (claim 2): repeated 3-D points must project
/// bitwise-identically — the full-2pi revolve annulus wall is a slit
/// polygon traversing its seam twice. Byte-identical rebuild plus
/// watertightness of the washer exercises the cancellation on the
/// PLANAR slit faces (top/bottom annuli).
#[test]
fn probe_slit_washer_rebuild() {
    use geom_core::Vec2;
    use sweep::{Revolution, RevolveAxis, revolve};
    let profile = validated(
        SketchPlane::xy(),
        vec![lp(&[(1.0, 0.0), (2.0, 0.0), (2.0, 1.0), (1.0, 1.0)])],
    );
    let body = revolve(
        &profile,
        RevolveAxis {
            origin: Point2::new(0.0, 0.0),
            dir: Vec2::new(0.0, 1.0),
        },
        Revolution::Full,
        Tol::witness(),
    )
    .expect("revolve")
    .body;
    let m1 = tessellate(&body, 1e-2, Tol::witness()).unwrap();
    let m2 = tessellate(&body, 1e-2, Tol::witness()).unwrap();
    assert_eq!(dump(&m1), dump(&m2), "washer rebuild not byte-identical");
    assert_eq!(check_mesh(&m1), Ok(()), "washer not watertight");
    assert!(triangle_count(&m1) > 0);
}
