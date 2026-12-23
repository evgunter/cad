//! Measurement rows: BOXFINISH's open P1 rows re-taken after the read
//! door and the reader door. They print and assert nothing; run with
//! `cargo nextest run -p sweep -E 'test(/^remeasure_after_the_doors::/)' --run-ignored all --no-capture`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use geom::Surface;
use geom_core::sym::with_session_rules;
use geom_core::test_support::RawEnds as _;
use geom_core::{
    Band, Bounds, Interval, ParamSymbol, Point2, Real, Sym, SymBudget, SymRules, Tol, Vec3,
};
use profile::test_support::bulge_loop;
use profile::{ConstructedProfile, Open, Profile, SketchPlane, Start};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::Body;

type Boxed = Sym<Interval>;

fn c(x: f64) -> Boxed {
    Boxed::from_f64(x)
}

fn param(name: &str, lo: f64, hi: f64) -> Boxed {
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(lo, hi),
        lo,
        hi,
    )
}

fn mid(x: Boxed) -> f64 {
    0.5 * (x.lo() + x.hi())
}

fn width3(v: Vec3<Boxed>) -> f64 {
    [v.x, v.y, v.z]
        .into_iter()
        .map(|x| x.hi() - x.lo())
        .fold(0.0, f64::max)
}

fn label(body: &Body<Boxed>, face: topo::FaceKey) -> String {
    match body.face_surface(face) {
        Ok(Surface::Plane { frame }) => {
            let n = frame.axis();
            let name = if mid(n.z) > 0.5 {
                "top"
            } else if mid(n.z) < -0.5 {
                "bottom"
            } else {
                "wall"
            };
            format!("{name}({:.2},{:.2},{:.2})", mid(n.x), mid(n.y), mid(n.z))
        }
        Ok(other) => format!("{:?}", core::mem::discriminant(other)),
        Err(e) => format!("{e:?}"),
    }
}

/// Rows 1 and 2: each aim of the extrude door's unit slab, per face, at
/// depth `1 ± half`.
#[test]
#[ignore = "measurement: cargo nextest run -p sweep -E 'test(/^remeasure_after_the_doors::/)' --run-ignored all --no-capture"]
fn remeasure_door_slab_each_aim_per_face() {
    let tol = Tol::witness();
    let band = Band::linear(tol).unwrap();
    let budget = SymBudget {
        max_terms: 64,
        max_degree: 8,
    };
    for half in [
        0.025, 0.04, 0.05, 0.06, 0.09, 0.1, 0.12, 0.15, 0.2, 0.25, 0.3, 0.45, 0.46, 0.5, 0.6,
    ] {
        geom_core::sym::with_session(budget, || {
            let h = param("boxed_door_parameter", 1.0 - half, 1.0 + half);
            let square = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]
                .iter()
                .map(|&(x, y)| (Point2::new(c(x), c(y)), c(0.0)))
                .collect();
            let profile = Profile::new(SketchPlane::<Boxed>::xy(), vec![bulge_loop(square)])
                .validate(tol)
                .unwrap();
            let built = extrude(
                &profile,
                Extrusion::Distance {
                    depth: h,
                    side: ExtrudeSide::Along,
                },
                tol,
            );
            let body = match built {
                Ok(b) => b.body.into_body(),
                Err(e) => {
                    println!("REMEASURE slab ±{half} | door refuses | {e:?}");
                    return;
                }
            };
            let labels: std::collections::BTreeMap<String, String> = body
                .faces()
                .map(|(f, _)| (format!("{f:?}"), label(&body, f)))
                .collect();
            for r in topo::test_support::each_aim(&body, band) {
                let key = r.split(':').next().unwrap_or("").to_owned();
                let short: String = r.chars().take(1400).collect();
                println!(
                    "REMEASURE slab ±{half} | {} | {short}",
                    labels.get(&key).cloned().unwrap_or_default()
                );
            }
            let rays: String = format!("{:?}", topo::test_support::aimed_rays(&body, band))
                .chars()
                .take(200)
                .collect();
            println!("REMEASURE slab ±{half} | reader | {rays}");
        });
    }
}

/// Row 9's closing test: a rectangle `[0, w] × [0, 1]`, its right side
/// at `w = 2 ± h` and every corner filleted at `r = 0.25 ± h/5`,
/// extruded by `1` at the symbolic box scalar; each wall's `u_ref`
/// width.
#[test]
#[ignore = "measurement: cargo nextest run -p sweep -E 'test(/^remeasure_after_the_doors::/)' --run-ignored all --no-capture"]
fn remeasure_filleted_rectangle_wall_u_ref() {
    let tol = Tol::witness();
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let quarter = core::f64::consts::FRAC_PI_2;
    fn rect<T: profile::ArcCarrierScalar>(
        w: T,
        r: T,
        quarter: f64,
        t: Tol,
    ) -> Result<profile::ConstructedLoop<T>, profile::PathError<T>> {
        let k = T::from_f64;
        let p = Open
            .at(Point2::new(k(1.0), k(0.0)))
            .angle(k(0.0), t)?
            .fillet(r, t)?
            .at(Point2::new(w, k(0.5)), t)?
            .angle(k(quarter), t)?
            .fillet(r, t)?
            .at(Point2::new(k(1.0), k(1.0)), t)?
            .angle(k(2.0 * quarter), t)?
            .fillet(r, t)?
            .at(Point2::new(k(0.0), k(0.5)), t)?
            .angle(k(-quarter), t)?
            .fillet(r, t)?;
        Ok(p.to(Start, t)?.loop_)
    }
    let (_, structure) = ConstructedProfile::new(
        SketchPlane::xy(),
        vec![rect(2.0_f64, 0.25, quarter, tol).expect("the f64 loop")],
    )
    .validate_recording(tol)
    .expect("the f64 profile validates");
    for h in [0.0, 1e-6, 0.01, 0.05, 0.1] {
        with_session_rules(budget, SymRules::shipped(), || {
            let w = if h == 0.0 {
                c(2.0)
            } else {
                param("fillet_rect_w", 2.0 - h, 2.0 + h)
            };
            let r = if h == 0.0 {
                c(0.25)
            } else {
                param("fillet_rect_r", 0.25 - h / 5.0, 0.25 + h / 5.0)
            };
            let lp = match rect(w, r, quarter, tol) {
                Ok(lp) => lp,
                Err(e) => {
                    println!("REMEASURE fillet ±{h} | path refuses | {e:?}");
                    return;
                }
            };
            let profile = match ConstructedProfile::new(SketchPlane::xy(), vec![lp])
                .validate_guided(tol, &structure)
            {
                Ok(p) => p,
                Err(e) => {
                    println!("REMEASURE fillet ±{h} | validate refuses | {e:?}");
                    return;
                }
            };
            let body = match extrude(
                &profile,
                Extrusion::Distance {
                    depth: c(1.0),
                    side: ExtrudeSide::Along,
                },
                tol,
            ) {
                Ok(b) => b.body.into_body(),
                Err(e) => {
                    println!("REMEASURE fillet ±{h} | door refuses | {e:?}");
                    return;
                }
            };
            for (f, _) in body.faces() {
                match body.face_surface(f) {
                    Ok(Surface::Cylinder { frame, .. }) => println!(
                        "REMEASURE fillet ±{h} | cylinder wall | u_ref width {:e} | u_ref ({:.4},{:.4},{:.4})",
                        width3(frame.u_ref()),
                        mid(frame.u_ref().x),
                        mid(frame.u_ref().y),
                        mid(frame.u_ref().z)
                    ),
                    Ok(Surface::Plane { frame }) => println!(
                        "REMEASURE fillet ±{h} | plane {} | u_ref width {:e} | normal width {:e}",
                        label(&body, f),
                        width3(frame.u_ref()),
                        width3(frame.axis())
                    ),
                    other => println!("REMEASURE fillet ±{h} | other | {other:?}"),
                }
            }
        });
    }
}
