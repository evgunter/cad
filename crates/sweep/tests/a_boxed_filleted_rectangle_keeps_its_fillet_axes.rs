//! **A filleted rectangle extruded over a macroscopic box stores each
//! fillet wall's `u_ref` with no width**: a rectangle `[0, w] × [0, 1]`
//! drawn with the path verbs along exact axes (`toward`), its right side
//! at `w = 2 ± h` and every corner filleted at `r = 0.25 ± h/5`,
//! validated guided by its `f64` record as a drive does, and extruded
//! by `1` at the symbolic box scalar. A line×line fillet records its
//! radials (its legs' directors turned), so each fillet cylinder's
//! `u_ref` is an axis over the whole box.
//!
//! The closing test of
//! `work/boxfinish/fillet-side-and-centre-arcs-and-off-axis-hops-record-no-direction.md`.
//! The profile validates over the box (`profile`'s
//! `a_filleted_rectangle_along_its_axes_validates_over_a_box`), and the
//! extrude door then refuses the tangent seam between a fillet cylinder
//! and its plane wall (`TangentHull`), so the row is ignored until that
//! door certifies it.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::sym::with_session_rules;
use geom_core::{Bounds, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules, Tol, Vec3};
use profile::{
    ArcCarrierScalar, ConstructedLoop, ConstructedProfile, Open, PathError, SketchPlane, Start,
};
use sweep::{ExtrudeSide, Extrusion, extrude};

type Boxed = Sym<Interval>;

fn param(name: &str, c: f64, h: f64) -> Boxed {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(c - h, c + h),
        c - h,
        c + h,
    )
}

fn width3(v: Vec3<Boxed>) -> f64 {
    [v.x, v.y, v.z]
        .into_iter()
        .map(|x| x.hi() - x.lo())
        .fold(0.0, f64::max)
}

/// The rectangle, each side a line through an authored point along an
/// exact axis, each corner filleted at `r`.
fn rect<T: ArcCarrierScalar>(w: T, r: T, t: Tol) -> Result<ConstructedLoop<T>, PathError<T>> {
    let k = T::from_f64;
    let p = Open
        .at(Point2::new(k(1.0), k(0.0)))
        .toward(k(1.0), k(0.0), t)?
        .fillet(r, t)?
        .at(Point2::new(w, k(0.5)), t)?
        .toward(k(0.0), k(1.0), t)?
        .fillet(r, t)?
        .at(Point2::new(k(1.0), k(1.0)), t)?
        .toward(k(-1.0), k(0.0), t)?
        .fillet(r, t)?
        .at(Point2::new(k(0.0), k(0.5)), t)?
        .toward(k(0.0), k(-1.0), t)?
        .fillet(r, t)?;
    Ok(p.to(Start, t)?.loop_)
}

#[test]
#[ignore = "the extrude door refuses a fillet's tangent seam over the box (TangentHull); run: cargo nextest run -p sweep -E 'test(/a_boxed_filleted_rectangle_keeps_its_fillet_axes/)' --run-ignored all"]
fn a_boxed_filleted_rectangle_keeps_its_fillet_axes() {
    let tol = Tol::witness();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let (_, structure) = ConstructedProfile::new(
        SketchPlane::xy(),
        vec![rect(2.0_f64, 0.25, tol).expect("the f64 loop")],
    )
    .validate_recording(tol)
    .expect("the f64 profile validates");
    for h in [0.01, 0.1] {
        with_session_rules(budget, SymRules::shipped(), || {
            let (w, r) = (param("rect_w", 2.0, h), param("rect_r", 0.25, h / 5.0));
            let lp = rect(w, r, tol).unwrap_or_else(|e| panic!("±{h}: the path refuses {e:?}"));
            let profile = ConstructedProfile::new(SketchPlane::xy(), vec![lp])
                .validate_guided(tol, &structure)
                .unwrap_or_else(|e| panic!("±{h}: validation refuses {e:?}"));
            let body = extrude(
                &profile,
                Extrusion::Distance {
                    depth: Boxed::from_f64(1.0),
                    side: ExtrudeSide::Along,
                },
                tol,
            )
            .unwrap_or_else(|e| panic!("±{h}: the door refuses {e:?}"))
            .body
            .into_body();
            let mut cylinders = 0;
            for (f, _) in body.faces() {
                if let Ok(Surface::Cylinder { frame, .. }) = body.face_surface(f) {
                    cylinders += 1;
                    let wide = width3(frame.u_ref());
                    assert!(
                        wide == 0.0,
                        "±{h}: fillet wall {f:?}'s u_ref is {wide:e} wide"
                    );
                }
            }
            assert_eq!(cylinders, 4, "±{h}: one cylinder wall per fillet");
        });
    }
}
