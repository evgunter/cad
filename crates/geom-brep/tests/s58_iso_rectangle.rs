//! **S58 / #649: the iso-rectangle predicate, on all four curved
//! kinds.**
//!
//! `props`' closed forms integrate `area = r·Δu·(hi − lo)` and its
//! per-kind siblings, whose premise is that the face's domain in
//! `(u, v)` is an iso-parameter RECTANGLE. Until S58 that premise was
//! tested three different ways to three different strengths, and the
//! way three of the four kinds tested it — grouping rims on
//! `(level, direction)` and requiring the per-group span SUMS to agree
//! — is not a shape test. A cross-shaped domain whose arm width is
//! exactly half the u-extent makes every group sum to the same `Δu`
//! and passed: `topo::mass_properties` then certified a **19%-low**
//! volume with `volume_pad = 0.0` (#649).
//!
//! The one named predicate is `geom_brep::RimRead::Level`: **every rim sits at
//! one of the face's two extreme `v`-levels**. `w(v)`, the total
//! `u`-measure at height `v`, can change only at a rim level (between
//! levels the boundary is meridians, which move no `u`-endpoint), so
//! the rule forces `w ≡ Δu` — exactly the premise. It was already in
//! the tree on ONE arm, inside `torus()`, for a periodicity reason;
//! this suite is the record that it now governs all four.
//!
//! **The flux lanes have since left the premise.** They integrate the
//! region the boundary actually bounds — chart Green forms on the
//! cylinder and torus, the boundary's vector area on the cone,
//! Gauss–Bonnet on the sphere — so their rows below MEASURE the plus
//! and the L at their exact areas; the predicate is the shape door's,
//! `mesh`'s, and it still refuses the plus by name.
//!
//! Every row is built as key-free `LoopEdge`s and run through the
//! public `curved_face`, the same entry `topo::mass_properties` uses
//! per face. The controls are load-bearing: a rectangle of the same
//! extent must still be ACCEPTED and its area must still be EXACT, so
//! a rule that refused everything could not make this suite green.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use crate::shared::point::{p3, v3};
use crate::shared::tol::{band, eps};
use crate::shared::topo::edge;
use geom::Curve3;
use geom::Surface;
use geom_brep::props::{
    LoopEdge, MaterialSign, PropsError, boundary_material_sign, curved_face, require_iso_rectangle,
};
use geom_core::Sign;

/// Rim/meridian carrier factories for one surface kind.
type Rim<'a> = &'a dyn Fn(f64, f64, f64, u32, u32) -> LoopEdge<f64>;
type Mer<'a> = &'a dyn Fn(f64, f64, f64, u32, u32) -> LoopEdge<f64>;
/// An owned one, for the kit below to hand back.
type EdgeFn = Box<dyn Fn(f64, f64, f64, u32, u32) -> LoopEdge<f64>>;

/// The cylinder of radius `r` about +Z, with its rim (a coaxial
/// circle at height `v`) and meridian (an axial line at azimuth `u`)
/// carrier factories. Three rows below want the same three things;
/// this is their one home. The sphere, cone and torus rows keep their
/// own factories inline — each is used once, and the geometry IS the
/// row.
fn cylinder_kit(r: f64) -> (Surface<f64>, EdgeFn, EdgeFn) {
    let s = Surface::Cylinder {
        frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(r, geom_core::Tol::witness()),
    };
    let rim = move |v: f64, u0: f64, u1: f64, a: u32, b: u32| {
        edge(
            Curve3::circle(
                p3(0.0, 0.0, v),
                v3(0.0, 0.0, 1.0),
                geom_core::Size::fixture(r),
                v3(1.0, 0.0, 0.0),
            ),
            u0,
            u1,
            a,
            b,
        )
    };
    let mer = move |u: f64, v0: f64, v1: f64, a: u32, b: u32| {
        edge(
            Curve3::line(
                p3(r * u.cos(), r * u.sin(), 0.0),
                geom_core::UnitVec3::exact_z(),
            ),
            v0,
            v1,
            a,
            b,
        )
    };
    (s, Box::new(rim), Box::new(mer))
}

/// The genuine iso-rectangle `[u0,u1] × [v0,v1]`, walked CCW.
fn rect_loop(rim: Rim, mer: Mer, v0: f64, v1: f64, u0: f64, u1: f64) -> Vec<LoopEdge<f64>> {
    vec![
        rim(v0, u0, u1, 0, 1),
        mer(u1, v0, v1, 1, 2),
        rim(v1, u1, u0, 2, 3),
        mer(u0, v1, v0, 3, 0),
    ]
}

/// The PLUS/CROSS domain: a column `u ∈ [−uc, uc]` over the full
/// `[v0, v3]`, plus two arms out to `±uo` over the INTERIOR band
/// `[v1, v2]`. With `uo − uc = uc` every rim group sums to `2·uc`, so
/// the pre-S58 sum rule accepted it on cylinder, cone and sphere.
#[allow(clippy::too_many_arguments)]
fn plus_loop(
    rim: Rim,
    mer: Mer,
    v0: f64,
    v1: f64,
    v2: f64,
    v3v: f64,
    uc: f64,
    uo: f64,
) -> Vec<LoopEdge<f64>> {
    vec![
        rim(v0, -uc, uc, 0, 1),
        mer(uc, v0, v1, 1, 2),
        rim(v1, uc, uo, 2, 3),
        mer(uo, v1, v2, 3, 4),
        rim(v2, uo, uc, 4, 5),
        mer(uc, v2, v3v, 5, 6),
        rim(v3v, uc, -uc, 6, 7),
        mer(-uc, v3v, v2, 7, 8),
        rim(v2, -uc, -uo, 8, 9),
        mer(-uo, v2, v1, 9, 10),
        rim(v1, -uo, -uc, 10, 11),
        mer(-uc, v1, v0, 11, 0),
    ]
}

/// The control must be ACCEPTED and its area EXACT (relative, since the
/// closed form is a product of stored quantities).
fn accepts_exactly(kind: &str, s: &Surface<f64>, edges: &[LoopEdge<f64>], exact_area: f64) {
    let band = band();
    match curved_face(s, edges, geom_brep::FaceSense::ALONG, band) {
        Ok(fc) => {
            let rel = (fc.area - exact_area).abs() / exact_area;
            assert!(
                rel < 1e-12,
                "{kind}: control rectangle area {:.15e} != exact {exact_area:.15e} (rel {rel:.3e})",
                fc.area
            );
        }
        Err(e) => panic!("{kind}: the control ISO-RECTANGLE was refused: {e:?}"),
    }
}

/// A cylinder domain bounded by rims and rulings measures at its exact
/// chart area, scaled by the radius.
fn measures_exactly(kind: &str, s: &Surface<f64>, edges: &[LoopEdge<f64>], exact_area: f64) {
    let fc = curved_face(s, edges, geom_brep::FaceSense::ALONG, band())
        .unwrap_or_else(|e| panic!("{kind}: the rim-and-ruling domain was refused: {e:?}"));
    let rel = (fc.area - exact_area).abs() / exact_area;
    assert!(
        rel < 1e-12,
        "{kind}: area {:.15e} != exact {exact_area:.15e} (rel {rel:.3e})",
        fc.area
    );
}

// ---------------------------------------------------------------------
// The four kinds, each with its own control
// ---------------------------------------------------------------------

/// Shared plus geometry in `(u, v)`: `uo − uc == uc`, so every rim
/// group sums to `2·uc` and the span-sum rule alone cannot see it.
const UC: f64 = 0.5;
const UO: f64 = 1.0;

/// The plus's chart area: the column and the two arms.
fn plus_area(v0: f64, v1: f64, v2: f64, v3: f64) -> f64 {
    2.0 * UC * (v3 - v0) + 2.0 * (UO - UC) * (v2 - v1)
}

#[test]
fn cylinder_plus_domain_and_the_rectangle_both_measure() {
    let r = 0.010;
    let (s, rim, mer) = cylinder_kit(r);
    let (a0, a1, a2, a3) = (0.0, 0.006, 0.014, 0.020);
    accepts_exactly(
        "cylinder",
        &s,
        &rect_loop(&rim, &mer, a0, a3, -UO, UO),
        r * 2.0 * UO * (a3 - a0),
    );
    measures_exactly(
        "cylinder",
        &s,
        &plus_loop(&rim, &mer, a0, a1, a2, a3, UC, UO),
        r * plus_area(a0, a1, a2, a3),
    );
}

#[test]
fn cone_plus_domain_and_the_rectangle_both_measure() {
    let alpha: f64 = 0.5;
    let (sa, ca) = alpha.sin_cos();
    let s = Surface::Cone {
        frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        slope: geom::ConeSlope::fixture_half_angle(alpha),
    };
    let rim = move |v: f64, u0: f64, u1: f64, a: u32, b: u32| {
        edge(
            Curve3::circle(
                p3(0.0, 0.0, v * ca),
                v3(0.0, 0.0, 1.0),
                geom_core::Size::fixture(v * sa),
                v3(1.0, 0.0, 0.0),
            ),
            u0,
            u1,
            a,
            b,
        )
    };
    let mer = move |u: f64, v0: f64, v1: f64, a: u32, b: u32| {
        edge(
            Curve3::line(
                p3(0.0, 0.0, 0.0),
                crate::shared::point::unit3(sa * u.cos(), sa * u.sin(), ca),
            ),
            v0,
            v1,
            a,
            b,
        )
    };
    let (a0, a1, a2, a3) = (0.010, 0.014, 0.018, 0.020);
    accepts_exactly(
        "cone",
        &s,
        &rect_loop(&rim, &mer, a0, a3, -UO, UO),
        sa * 2.0 * UO * (a3 * a3 - a0 * a0) / 2.0,
    );
    // The vector area reads the plus as it reads the rectangle, at
    // `sin α·Δu·(v_hi² − v_lo²)/2` per chart rectangle; the shape door
    // still refuses it by the one named predicate.
    let plus = plus_loop(&rim, &mer, a0, a1, a2, a3, UC, UO);
    measures_exactly(
        "cone",
        &s,
        &plus,
        sa * plus_area(a0 * a0, a1 * a1, a2 * a2, a3 * a3) / 2.0,
    );
    assert_eq!(
        require_iso_rectangle(&s, &plus, band()),
        Err(PropsError::NotIsoRectangle {
            what: geom_brep::RimRead::Level.key()
        })
    );
}

#[test]
fn sphere_plus_domain_and_the_rectangle_both_measure() {
    let rs = 0.010;
    let s = Surface::Sphere {
        frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(rs, geom_core::Tol::witness()),
    };
    let rim = move |v: f64, u0: f64, u1: f64, a: u32, b: u32| {
        edge(
            Curve3::circle(
                p3(0.0, 0.0, rs * v.sin()),
                v3(0.0, 0.0, 1.0),
                geom_core::Size::fixture(rs * v.cos()),
                v3(1.0, 0.0, 0.0),
            ),
            u0,
            u1,
            a,
            b,
        )
    };
    let mer = move |u: f64, v0: f64, v1: f64, a: u32, b: u32| {
        edge(
            Curve3::circle(
                p3(0.0, 0.0, 0.0),
                v3(u.sin(), -u.cos(), 0.0),
                geom_core::Size::fixture(rs),
                v3(u.cos(), u.sin(), 0.0),
            ),
            v0,
            v1,
            a,
            b,
        )
    };
    let (a0, a1, a2, a3) = (0.2f64, 0.5f64, 0.9f64, 1.2f64);
    accepts_exactly(
        "sphere",
        &s,
        &rect_loop(&rim, &mer, a0, a3, -UO, UO),
        rs * rs * 2.0 * UO * (a3.sin() - a0.sin()),
    );
    // Gauss–Bonnet reads the plus as it reads the rectangle; the shape
    // door, `mesh`'s, still refuses it by the one named predicate.
    let plus = plus_loop(&rim, &mer, a0, a1, a2, a3, UC, UO);
    measures_exactly(
        "sphere",
        &s,
        &plus,
        rs * rs * plus_area(a0.sin(), a1.sin(), a2.sin(), a3.sin()),
    );
    assert_eq!(
        require_iso_rectangle(&s, &plus, band()),
        Err(PropsError::NotIsoRectangle {
            what: geom_brep::RimRead::Level.key()
        })
    );
}

#[test]
fn torus_plus_domain_and_the_rectangle_both_measure() {
    let (rr, r0) = (0.020f64, 0.005f64);
    let s = Surface::Torus {
        frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        ring: geom::RingTorus::fixture(rr, r0, geom_core::Tol::witness()),
    };
    let rim = move |v: f64, u0: f64, u1: f64, a: u32, b: u32| {
        edge(
            Curve3::circle(
                p3(0.0, 0.0, r0 * v.sin()),
                v3(0.0, 0.0, 1.0),
                geom_core::Size::fixture(rr + r0 * v.cos()),
                v3(1.0, 0.0, 0.0),
            ),
            u0,
            u1,
            a,
            b,
        )
    };
    let mer = move |u: f64, v0: f64, v1: f64, a: u32, b: u32| {
        edge(
            Curve3::circle(
                p3(rr * u.cos(), rr * u.sin(), 0.0),
                v3(u.sin(), -u.cos(), 0.0),
                geom_core::Size::fixture(r0),
                v3(u.cos(), u.sin(), 0.0),
            ),
            v0,
            v1,
            a,
            b,
        )
    };
    let (a0, a1, a2, a3) = (0.2f64, 0.5f64, 0.9f64, 1.2f64);
    let band_area = |du: f64, x: f64, y: f64| r0 * du * (rr * (y - x) + r0 * (y.sin() - x.sin()));
    accepts_exactly(
        "torus",
        &s,
        &rect_loop(&rim, &mer, a0, a3, -UO, UO),
        band_area(2.0 * UO, a0, a3),
    );
    // The plus is the column and the two arms: the Green form reads it
    // whole, at the sum of the three bands' areas.
    measures_exactly(
        "torus",
        &s,
        &plus_loop(&rim, &mer, a0, a1, a2, a3, UC, UO),
        band_area(2.0 * UC, a0, a3) + band_area(2.0 * (UO - UC), a1, a2),
    );
}

// ---------------------------------------------------------------------
// The rest of #649's adversarial family, on the cylinder
// ---------------------------------------------------------------------

/// The cylinder rows of #649's probe that the SUM rule accepted:
/// tall-armed plus (−49.98%), double-plus (−47.37%), Z-staircase
/// (−28.57%), and the L-shape the sum rule did catch. Each measures at
/// its exact chart area: none of the undercounts can recur on a lane
/// that integrates the region itself.
#[test]
fn the_whole_649_family_measures() {
    let r = 0.010;
    let (s, rim, mer) = cylinder_kit(r);
    let vtop = 0.020;

    // Tall arms: the undercount approaches −50%.
    for (a, b) in [(0.001, 0.019), (1e-5, vtop - 1e-5)] {
        measures_exactly(
            "cylinder tall-arm plus",
            &s,
            &plus_loop(&rim, &mer, 0.0, a, b, vtop, UC, UO),
            r * plus_area(0.0, a, b, vtop),
        );
    }

    // Double plus: two arm bands, four interior levels.
    let (z1, z2, z3, z4) = (0.0005, 0.0095, 0.0105, 0.0195);
    let dbl = vec![
        rim(0.0, -UC, UC, 0, 1),
        mer(UC, 0.0, z1, 1, 2),
        rim(z1, UC, UO, 2, 3),
        mer(UO, z1, z2, 3, 4),
        rim(z2, UO, UC, 4, 5),
        mer(UC, z2, z3, 5, 6),
        rim(z3, UC, UO, 6, 7),
        mer(UO, z3, z4, 7, 8),
        rim(z4, UO, UC, 8, 9),
        mer(UC, z4, vtop, 9, 10),
        rim(vtop, UC, -UC, 10, 11),
        mer(-UC, vtop, z4, 11, 12),
        rim(z4, -UC, -UO, 12, 13),
        mer(-UO, z4, z3, 13, 14),
        rim(z3, -UO, -UC, 14, 15),
        mer(-UC, z3, z2, 15, 16),
        rim(z2, -UC, -UO, 16, 17),
        mer(-UO, z2, z1, 17, 18),
        rim(z1, -UO, -UC, 18, 19),
        mer(-UC, z1, 0.0, 19, 0),
    ];
    measures_exactly(
        "cylinder double-plus",
        &s,
        &dbl,
        r * (2.0 * UC * vtop + 2.0 * (UO - UC) * ((z2 - z1) + (z4 - z3))),
    );

    // Z-staircase: two offset blocks, every group sum 1.0.
    let (v1, v2) = (0.006, 0.014);
    let stair = vec![
        rim(0.0, -1.0, 0.0, 0, 1),
        mer(0.0, 0.0, v1, 1, 2),
        rim(v1, 0.0, 1.0, 2, 3),
        mer(1.0, v1, vtop, 3, 4),
        rim(vtop, 1.0, 0.0, 4, 5),
        mer(0.0, vtop, v2, 5, 6),
        rim(v2, 0.0, -1.0, 6, 7),
        mer(-1.0, v2, 0.0, 7, 0),
    ];
    measures_exactly("cylinder Z-staircase", &s, &stair, r * (v2 + (vtop - v1)));

    // The L-shape: unequal group sums AND an interior level.
    let l_shape = vec![
        rim(0.0, -1.0, 0.0, 0, 1),
        mer(0.0, 0.0, v1, 1, 2),
        rim(v1, 0.0, 1.0, 2, 3),
        mer(1.0, v1, vtop, 3, 4),
        rim(vtop, 1.0, -1.0, 4, 5),
        mer(-1.0, vtop, 0.0, 5, 0),
    ];
    measures_exactly("cylinder L-shape", &s, &l_shape, r * (vtop + (vtop - v1)));
}

/// **Multi-arc rims at the two extremes still measure.** M5 PR 9
/// introduced the span-SUM rule for exactly this shape — a boolean-cut
/// or re-merged wall whose rim arrives as several arcs at one level —
/// and the level predicate must not take it away. The domain is the
/// same rectangle as the cylinder control, with each rim split in two
/// at an interior `u`; the area must be identical.
#[test]
fn multi_arc_rims_at_the_extremes_still_measure() {
    let r = 0.010;
    let (s, rim, mer) = cylinder_kit(r);
    let (v0, v1) = (0.0, 0.020);
    // Bottom rim as two arcs [-1, 0.25] and [0.25, 1]; top likewise.
    let split = vec![
        rim(v0, -1.0, 0.25, 0, 1),
        rim(v0, 0.25, 1.0, 1, 2),
        mer(1.0, v0, v1, 2, 3),
        rim(v1, 1.0, -0.4, 3, 4),
        rim(v1, -0.4, -1.0, 4, 5),
        mer(-1.0, v1, v0, 5, 0),
    ];
    accepts_exactly("cylinder multi-arc rim", &s, &split, r * 2.0 * (v1 - v0));
}

// ---------------------------------------------------------------------
// S80: the door that reached the rim-side derivation without the
// predicate
// ---------------------------------------------------------------------

/// Every rotation of one edge cycle. A face's outer loop is a CYCLE;
/// which edge the owning body's half-edge flattening emits first is a
/// bookkeeping accident, and no answer about the face may depend on
/// it.
fn rotations(edges: &[LoopEdge<f64>]) -> Vec<Vec<LoopEdge<f64>>> {
    (0..edges.len())
        .map(|k| {
            let mut v = edges[k..].to_vec();
            v.extend_from_slice(&edges[..k]);
            v
        })
        .collect()
}

/// **The material-side gate answers a plus domain with ONE side, at
/// every rotation.**
///
/// The gate used to read the side off the FIRST rim, through
/// `lo + hi − 2v` — *which extreme is this rim at*. On a plus domain
/// that question has no answer: with the arms HIGH in the extent
/// (interior levels 0.016 and 0.018 against extremes 0.0 and 0.020),
/// rotation 0 answered `Encoded(Positive)` and rotation 2
/// `Encoded(Negative)` for the same face, so the gate was made to
/// refuse it. The cylinder arm now reads the sign of the chart Green
/// form's area, the flux's own reading, which is a fact about the
/// region and not about where the walk starts: every rotation answers,
/// and answers `+` (CCW about the outward normal).
///
/// Goes red if the side is read off one rim again (two rotations
/// disagree) or if the gate refuses the face it now measures.
#[test]
fn the_material_side_gate_answers_a_plus_domain_with_one_side() {
    let r = 0.010;
    let (s, rim, mer) = cylinder_kit(r);
    let band = band();
    let edges = plus_loop(&rim, &mer, 0.0, 0.016, 0.018, 0.020, UC, UO);
    for (k, rot) in rotations(&edges).into_iter().enumerate() {
        match boundary_material_sign(&s, &rot, band) {
            Ok(MaterialSign::Encoded(Sign::Positive)) => {}
            other => panic!("rotation {k}: the plus domain's side was not `+`: {other:?}"),
        }
    }
}

/// **The control: a rectangle still encodes a side, and encodes ONE.**
/// Load-bearing against the fix above — a gate that refused everything
/// would make tier 3's curved check 6 vacuous, which is the failure
/// mode opposite to the one being closed. Every rotation must answer,
/// and all rotations must answer the same sign.
#[test]
fn the_material_side_gate_answers_one_sign_on_a_rectangle() {
    let r = 0.010;
    let (s, rim, mer) = cylinder_kit(r);
    let band = band();
    let edges = rect_loop(&rim, &mer, 0.0, 0.020, -UO, UO);
    let sides: Vec<Sign> = rotations(&edges)
        .into_iter()
        .map(|rot| match boundary_material_sign(&s, &rot, band) {
            Ok(MaterialSign::Encoded(side)) => side,
            other => panic!("the control rectangle's side was not encoded: {other:?}"),
        })
        .collect();
    assert!(
        sides.iter().all(|x| *x == sides[0]),
        "one face, one side: {sides:?}"
    );
    // CCW over `[u0,u1] × [v0,v1]` with the chart normal outward: the
    // material is where a `sense: true` face's normal claims.
    assert_eq!(sides[0], Sign::Positive, "outward-wound wall reads +");
}

/// **The rim-free cone refuses at both doors, before any margin is
/// metered at `cone_arm`'s fallback.** `cone_arm` computes the
/// azimuthal lever from the first rim and falls back to `1.0` when
/// there is none — a lever that is not a length of this model at all.
/// Two generators and nothing else do not close: the material-side
/// gate and the flux lane both refuse the open loop on the closure
/// decision they share ([`PropsError::ChartLoopOpen`]), and neither reads a rim.
#[test]
fn a_rim_free_cone_refuses_at_both_doors() {
    let alpha: f64 = 0.5;
    let (sa, ca) = alpha.sin_cos();
    let s = Surface::Cone {
        frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        slope: geom::ConeSlope::fixture_half_angle(alpha),
    };
    let mer = |u: f64, v0: f64, v1: f64, a: u32, b: u32| {
        edge(
            Curve3::line(
                p3(0.0, 0.0, 0.0),
                crate::shared::point::unit3(sa * u.cos(), sa * u.sin(), ca),
            ),
            v0,
            v1,
            a,
            b,
        )
    };
    // Two generators and nothing else: no rim to take a lever from.
    let edges = vec![mer(0.0, 0.010, 0.020, 0, 1), mer(1.0, 0.020, 0.010, 1, 0)];
    let band = band();
    let gate = boundary_material_sign(&s, &edges, band);
    assert!(
        matches!(gate, Err(PropsError::ChartLoopOpen)),
        "the gate must refuse the open rim-free loop: {gate:?}"
    );
    assert!(
        matches!(
            curved_face(&s, &edges, geom_brep::FaceSense::ALONG, band),
            Err(PropsError::ChartLoopOpen)
        ),
        "and so must the flux lane"
    );
}

// ---------------------------------------------------------------------
// S77: the rimless band, and what its side rests on
// ---------------------------------------------------------------------

/// The rimless sphere band (M2 PR 5's axis-touching full revolve) has
/// no rim to place at an extreme, so the iso predicate is vacuous on
/// it; the flux lane reads it by Gauss–Bonnet like any sphere face.
/// These two rows are its evidence: the hemisphere measures exactly,
/// and a lune bounded by meridians on two DIFFERENT great circles is
/// measured at its OWN width, never at π. Both poles lie on the loop of
/// either, so the side is the bit's alone.
///
/// The same hemisphere split at ±π/4 instead of at its poles still
/// measures `2πR²`; that row lives in `cert1_sphere_polar.rs` with the
/// rest of the polar pins.
#[test]
fn the_rimless_band_measures_the_hemisphere_it_is_written_for() {
    let rs = 0.010;
    let s = Surface::Sphere {
        frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(rs, geom_core::Tol::witness()),
    };
    // The great circle whose plane contains the axis at azimuth `u`;
    // its parameter IS the latitude, so `[−π/2, π/2]` is the half at
    // azimuth `u` and `[π/2, 3π/2]` the half at `u + π`.
    let great = |u: f64, v0: f64, v1: f64, a: u32, b: u32| {
        edge(
            Curve3::circle(
                p3(0.0, 0.0, 0.0),
                v3(u.sin(), -u.cos(), 0.0),
                geom_core::Size::fixture(rs),
                v3(u.cos(), u.sin(), 0.0),
            ),
            v0,
            v1,
            a,
            b,
        )
    };
    let half = core::f64::consts::FRAC_PI_2;
    let hemisphere = vec![
        great(0.0, -half, half, 0, 1),
        great(0.0, half, 3.0 * half, 1, 0),
    ];
    accepts_exactly(
        "rimless hemisphere",
        &s,
        &hemisphere,
        2.0 * core::f64::consts::PI * rs * rs,
    );

    // **The sense BIT is what the band's side rests on, and the two
    // words answer differently.** The domain is the same patch either
    // way, so the area does not move; the flux's radial term is the
    // one thing the bit selects, so the reversed band measures the
    // same hemisphere with the opposite material side. A door that
    // ignored its sense argument would pass the row above and red
    // here. Asserted as an EXACT negation because a conditional
    // negation is exact — the bit selects, it does not scale.
    let out = curved_face(&s, &hemisphere, geom_brep::FaceSense::ALONG, band())
        .expect("the outward hemisphere measures");
    let inward = curved_face(&s, &hemisphere, geom_brep::FaceSense::AGAINST, band())
        .expect("the inward hemisphere measures");
    assert_eq!(
        inward.area.to_bits(),
        out.area.to_bits(),
        "the sense bit selects a material side, not a domain"
    );
    assert_eq!(
        inward.flux.to_bits(),
        (-out.flux).to_bits(),
        "the rimless band's flux side IS the face's sense bit: {} vs {}",
        out.flux,
        inward.flux
    );
    assert!(
        out.flux > 0.0,
        "anti-vacuity: the two senses must differ, so the flux cannot be zero ({})",
        out.flux
    );
}

#[test]
fn a_lune_on_two_great_circles_is_not_a_rimless_band() {
    let rs = 0.010;
    let s = Surface::Sphere {
        frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        radius: geom::Radius::fixture(rs, geom_core::Tol::witness()),
    };
    let great = |u: f64, v0: f64, v1: f64, a: u32, b: u32| {
        edge(
            Curve3::circle(
                p3(0.0, 0.0, 0.0),
                v3(u.sin(), -u.cos(), 0.0),
                geom_core::Size::fixture(rs),
                v3(u.cos(), u.sin(), 0.0),
            ),
            v0,
            v1,
            a,
            b,
        )
    };
    let half = core::f64::consts::FRAC_PI_2;
    // Pole to pole at azimuth 0, back pole to pole at azimuth π/2:
    // the two meridian planes a quarter turn apart. Which of the two
    // lunes between them this loop bounds is the loop's own statement
    // — interior-left about the outward normal puts the interior on
    // the `−u` side of a NORTHWARD meridian, so with `sense = true`
    // this is the THREE-quarter lune and with `sense = false` the
    // quarter one. `Δu = π` would measure either at the wrong width.
    let lune = vec![
        great(0.0, -half, half, 0, 1),
        great(half, half, -half, 1, 0),
    ];
    for (sense, du) in [(true, 3.0 * half), (false, half)] {
        let fc = curved_face(
            &s,
            &lune,
            geom_brep::FaceSense::of_same_sense(sense),
            band(),
        )
        .expect("a lune on two great circles measures at its own width");
        let exact = 2.0 * rs * rs * du;
        assert!(
            (fc.area - exact).abs() / exact < 1e-12,
            "sense = {sense}: area {:.15e} != {exact:.15e}",
            fc.area
        );
    }
}

/// **The torus gate reads an L-domain's side at every rotation.** The
/// old torus arm read its side off one corner — the anchor meridian's
/// `dv/dt` against the rim at its `t0` vertex — which a reflex corner
/// broke (`+ + − − + +` across the six rotations of one cycle) and the
/// rectangle premise had to fence off. The side is now the sign of the
/// chart Green form's area, which the whole boundary decides, so the L
/// encodes ONE side from every rotation and measures at the sum of its
/// two bands. Goes red if the side comes to depend on where the cycle
/// starts again.
#[test]
fn the_material_side_gate_reads_a_torus_l_domain_at_every_rotation() {
    let (rr, r0) = (0.020f64, 0.005f64);
    let s = Surface::Torus {
        frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
        ring: geom::RingTorus::fixture(rr, r0, geom_core::Tol::witness()),
    };
    let rim = move |v: f64, u0: f64, u1: f64, a: u32, b: u32| {
        edge(
            Curve3::circle(
                p3(0.0, 0.0, r0 * v.sin()),
                v3(0.0, 0.0, 1.0),
                geom_core::Size::fixture(rr + r0 * v.cos()),
                v3(1.0, 0.0, 0.0),
            ),
            u0,
            u1,
            a,
            b,
        )
    };
    let mer = move |u: f64, v0: f64, v1: f64, a: u32, b: u32| {
        edge(
            Curve3::circle(
                p3(rr * u.cos(), rr * u.sin(), 0.0),
                v3(u.sin(), -u.cos(), 0.0),
                geom_core::Size::fixture(r0),
                v3(u.cos(), u.sin(), 0.0),
            ),
            v0,
            v1,
            a,
            b,
        )
    };
    let band = band();
    // L: [0, 1.1] x [0.2, 0.45]  u  [0, 0.5] x [0.45, 0.7].
    let l = vec![
        rim(0.2, 0.0, 1.1, 0, 1),
        mer(1.1, 0.2, 0.45, 1, 2),
        rim(0.45, 1.1, 0.5, 2, 3),
        mer(0.5, 0.45, 0.7, 3, 4),
        rim(0.7, 0.5, 0.0, 4, 5),
        mer(0.0, 0.7, 0.2, 5, 0),
    ];
    let band_area = |du: f64, x: f64, y: f64| r0 * du * (rr * (y - x) + r0 * (y.sin() - x.sin()));
    measures_exactly(
        "torus L",
        &s,
        &l,
        band_area(1.1, 0.2, 0.45) + band_area(0.5, 0.45, 0.7),
    );
    for (k, rot) in rotations(&l).into_iter().enumerate() {
        match boundary_material_sign(&s, &rot, band) {
            Ok(MaterialSign::Encoded(Sign::Positive)) => {}
            other => panic!("rotation {k}: the torus L's side: {other:?}"),
        }
    }
    // The control: a torus rectangle still encodes ONE side.
    let rect = vec![
        rim(0.2, 0.0, 1.1, 0, 1),
        mer(1.1, 0.2, 0.7, 1, 2),
        rim(0.7, 1.1, 0.0, 2, 3),
        mer(0.0, 0.7, 0.2, 3, 0),
    ];
    let sides: Vec<Sign> = rotations(&rect)
        .into_iter()
        .map(|rot| match boundary_material_sign(&s, &rot, band) {
            Ok(MaterialSign::Encoded(side)) => side,
            other => panic!("the torus control rectangle was not encoded: {other:?}"),
        })
        .collect();
    assert!(
        sides.iter().all(|x| *x == sides[0]),
        "one face, one side: {sides:?}"
    );
}

/// **A sphere window with a rim near a pole is an iso rectangle**, at
/// `f64` and at the interval scalar: the window `[0, 1] × [v₀, v₁]` on
/// the unit sphere, its lower rim of radius 0.5 and its upper rim `kε`
/// from the axis (`k ∈ {10.5, 11, 15, 30, 100}`), its meridians running
/// between them. The rim sits at the face's extreme level, and the
/// shape door compares their latitude pairs; the extreme's cosine is
/// the one carried beside its level, not `√(1 − s²)` completed off the
/// sine, which near a pole is off by `≈ u/cos v` (up to all of `kε` at
/// ε = 1e-12) and refused or escalated these windows as
/// `geom_brep::RimRead::Level`. The flux lane measures them either way.
#[test]
fn a_sphere_window_with_a_rim_near_a_pole_is_an_iso_rectangle() {
    fn window<T: geom_core::Decide>(rc: f64) -> Vec<LoopEdge<T>> {
        let rim = |r: f64, u0: f64, u1: f64| {
            edge::<T>(
                Curve3::circle(
                    p3(0.0, 0.0, (1.0 - r * r).sqrt()),
                    v3(0.0, 0.0, 1.0),
                    geom_core::Size::fixture(T::from_f64(r)),
                    v3(1.0, 0.0, 0.0),
                ),
                u0,
                u1,
                0,
                0,
            )
        };
        let meridian = |u: f64, a: f64, b: f64| {
            edge::<T>(
                Curve3::circle(
                    p3(0.0, 0.0, 0.0),
                    v3(u.sin(), -u.cos(), 0.0),
                    geom_core::Size::fixture(T::from_f64(1.0)),
                    v3(u.cos(), u.sin(), 0.0),
                ),
                a,
                b,
                0,
                0,
            )
        };
        // Latitudes off their cosines, which `acos` reads well near 0.
        let (v0, v1) = (0.5_f64.acos(), rc.acos());
        vec![
            rim(0.5, 0.0, 1.0),
            meridian(1.0, v0, v1),
            rim(rc, 1.0, 0.0),
            meridian(0.0, v1, v0),
        ]
    }
    fn rows<T: geom_core::Decide>(scalar: &str) {
        let sphere = Surface::Sphere {
            frame: geom::Frame::new(p3(0.0, 0.0, 0.0), v3(0.0, 0.0, 1.0), v3(1.0, 0.0, 0.0)),
            radius: geom::Radius::fixture_at(1.0, geom_core::Tol::witness()),
        };
        for k in [10.5, 11.0, 15.0, 30.0, 100.0] {
            assert_eq!(
                require_iso_rectangle(&sphere, &window::<T>(k * eps()), band()),
                Ok(()),
                "a rim {k}ε from the axis at {scalar}"
            );
        }
    }
    rows::<f64>("f64");
    rows::<geom_core::Interval>("the interval scalar");
}
