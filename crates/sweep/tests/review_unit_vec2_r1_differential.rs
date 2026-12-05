//! Reviewer differential (PR 8364 at `da2c4afca8`, against its base
//! `2247d94daf`): each arc verb's loop through the constructed door and
//! through the table door, at `f64` (what validation stores and what an
//! extrude stores, by bits) and at `Sym<Interval>` over a narrow and a
//! wide box (the stage reached and the tier's decision counts).
//!
//! It writes to `$REVIEW_UNIT_VEC2_OUT` and asserts nothing: the file is
//! built in both trees and the outputs are diffed. `#[ignore]`d; run with
//! `REVIEW_UNIT_VEC2_OUT=<dir> cargo nextest run -p sweep -E
//! 'test(review_unit_vec2_r1)' --run-ignored all`.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::fmt::Write as _;

use geom_core::sym::{ParamSymbol, SymBudget, with_session};
use geom_core::{Interval, Point2, Real, Sym, Tol};
use profile::{ConstructedLoop, ConstructedProfile, Profile, SketchPlane, ValidatedProfile};
use sweep::{ExtrudeSide, Extrusion, extrude};

type S = Sym<Interval>;

fn tol() -> Tol {
    Tol::witness()
}

/// The verbs and the centre of each one's quantity, as
/// `profile::test_support::ARC_VERBS` lists them.
const VERBS: [(&str, f64); 15] = [
    ("circle", 0.05),
    ("split circle", 0.4),
    ("bulge", 0.4),
    ("bulge cw", -0.3),
    ("via", 5.0),
    ("via cw", 3.5),
    ("tangent", 1.0),
    ("tangent cw", -1.0),
    ("onto", 2.0),
    ("sweep", 1.0),
    ("sweep cw", 1.0),
    ("fillet", 0.25),
    ("arc len", 1.0),
    ("arc len cw", 1.0),
    ("radius", 2.0),
];

/// `profile::test_support::arc_verb_loop` as the reviewed head has it,
/// copied so that both trees build one constructed loop per verb.
#[allow(clippy::too_many_lines)]
fn verb_loop<T: profile::ArcCarrierScalar>(
    verb: &str,
    q: T,
    t: geom_core::Tol,
) -> profile::ConstructedLoop<T> {
    let l = T::from_f64;
    let p = |x: f64, y: f64| Point2::new(l(x), l(y));
    match verb {
        "circle" => profile::circle(p(0.3, 0.2), q, t).unwrap().loop_,
        "split circle" => {
            profile::circle_split(p(1.0, 0.5), q, 3, l(0.25), t)
                .unwrap()
                .loop_
        }
        "bulge" | "bulge cw" => {
            profile::Open
                .at(p(0.0, 0.0))
                .line_to(p(4.0, 0.0), t)
                .unwrap()
                .arc_to(
                    profile::Bulge {
                        p: p(4.0, 4.0),
                        b: q,
                    },
                    t,
                )
                .unwrap()
                .line_to(p(0.0, 4.0), t)
                .unwrap()
                .line_to(profile::Start, t)
                .unwrap()
                .loop_
        }
        "via" | "via cw" => {
            profile::Open
                .at(p(0.0, 0.0))
                .line_to(p(4.0, 0.0), t)
                .unwrap()
                .arc_to(
                    profile::Via {
                        q: Point2::new(q, l(2.0)),
                        p: p(4.0, 4.0),
                    },
                    t,
                )
                .unwrap()
                .line_to(p(0.0, 4.0), t)
                .unwrap()
                .line_to(profile::Start, t)
                .unwrap()
                .loop_
        }
        "tangent" | "tangent cw" => {
            let far = if verb == "tangent" { 2.0 } else { -2.0 };
            profile::Open
                .at(p(0.0, 0.0))
                .line_to(p(2.0, 0.0), t)
                .unwrap()
                .tangent()
                .tangent_arc_to(Point2::new(l(3.0), q), t)
                .unwrap()
                .line_to(p(0.0, far), t)
                .unwrap()
                .line_to(profile::Start, t)
                .unwrap()
                .loop_
        }
        "onto" => {
            profile::Open
                .at(p(0.0, 0.0))
                .toward(l(0.0), l(1.0), t)
                .unwrap()
                .line(q, t)
                .unwrap()
                .toward(l(1.0), l(0.0), t)
                .unwrap()
                .tangent_arc_to(p(0.25, 1.0), t)
                .unwrap()
                .arc_onto(profile::Start, t)
                .unwrap()
                .toward(l(-1.0), l(0.0), t)
                .unwrap()
                .loop_
        }
        "sweep" | "sweep cw" => {
            let side = if verb == "sweep" {
                profile::ArcSide::Left
            } else {
                profile::ArcSide::Right
            };
            profile::Open
                .at(p(0.0, 0.0))
                .angle(l(0.0), t)
                .unwrap()
                .arc_to(
                    profile::Sweep {
                        r: q,
                        side,
                        angle: l(core::f64::consts::FRAC_PI_2),
                    },
                    t,
                )
                .unwrap()
                .line_to(p(-1.0, if verb == "sweep" { 3.0 } else { -3.0 }), t)
                .unwrap()
                .line_to(profile::Start, t)
                .unwrap()
                .loop_
        }
        "fillet" => {
            let (east, north) = (0.0_f64, core::f64::consts::FRAC_PI_2);
            let (west, south) = (core::f64::consts::PI, -north);
            profile::Open
                .at(p(0.0, -1.0))
                .angle(l(east), t)
                .unwrap()
                .fillet(q, t)
                .unwrap()
                .at(p(1.0, 0.0), t)
                .unwrap()
                .angle(l(north), t)
                .unwrap()
                .fillet(q, t)
                .unwrap()
                .at(p(0.0, 1.0), t)
                .unwrap()
                .angle(l(west), t)
                .unwrap()
                .fillet(q, t)
                .unwrap()
                .at(p(-1.0, 0.0), t)
                .unwrap()
                .angle(l(south), t)
                .unwrap()
                .fillet(q, t)
                .unwrap()
                .to(profile::Start, t)
                .unwrap()
                .loop_
        }
        "arc len" | "arc len cw" => {
            let side = if verb == "arc len" {
                profile::ArcSide::Left
            } else {
                profile::ArcSide::Right
            };
            profile::Open
                .at(p(0.0, 0.0))
                .angle(l(0.0), t)
                .unwrap()
                .arc_to(
                    profile::ArcLen {
                        r: q,
                        side,
                        len: l(1.5),
                    },
                    t,
                )
                .unwrap()
                .line_to(p(-1.0, if verb == "arc len" { 3.0 } else { -3.0 }), t)
                .unwrap()
                .line_to(profile::Start, t)
                .unwrap()
                .loop_
        }
        // The `Radius` arrival, an arc extension off the tip, with a
        // fillet between it and a straight arrival: the extension's arc
        // and a fillet in its carrier form.
        "radius" => {
            profile::Open
                .at(p(2.0, -1.0))
                .toward(l(0.0), l(1.0), t)
                .unwrap()
                .line(l(1.0), t)
                .unwrap()
                .arc_fillet(
                    profile::Radius {
                        r: q,
                        side: profile::ArcSide::Left,
                    },
                    l(0.5),
                    t,
                )
                .unwrap()
                .toward(l(-1.0), l(0.0), t)
                .unwrap()
                .at(p(-1.0, 1.0), t)
                .unwrap()
                .line(l(1.0), t)
                .unwrap()
                .line_to(profile::Start, t)
                .unwrap()
                .loop_
        }
        other => panic!("no such verb: {other}"),
    }
}

fn out_dir() -> String {
    std::env::var("REVIEW_UNIT_VEC2_OUT").expect("REVIEW_UNIT_VEC2_OUT")
}

/// The validated profile and its unit slab, by Debug (which prints an
/// `f64` so that it reads back to its bits) and by sorted point bits.
fn dump(out: &mut String, what: &str, vp: Result<ValidatedProfile<f64>, profile::ProfileError>) {
    let vp = match vp {
        Ok(vp) => vp,
        Err(e) => {
            writeln!(out, "== {what}: validation refuses: {e:?}").unwrap();
            return;
        }
    };
    let text = format!("{vp:#?}").replace("UnitVec2(\n", "").replace("UnitVec2(", "");
    writeln!(out, "== {what}: validated\n{text}").unwrap();
    let side = ExtrudeSide::Along;
    match extrude(&vp, Extrusion::Distance { depth: 1.0, side }, tol()) {
        Err(e) => writeln!(out, "== {what}: the door refuses: {e:?}").unwrap(),
        Ok(slab) => {
            let body = &slab.body;
            let mut points: Vec<[u64; 3]> = body
                .points()
                .map(|(_, p)| [p.x.to_bits(), p.y.to_bits(), p.z.to_bits()])
                .collect();
            points.sort_unstable();
            writeln!(out, "== {what}: slab points").unwrap();
            for p in points {
                writeln!(out, "  {:016x} {:016x} {:016x}", p[0], p[1], p[2]).unwrap();
            }
            let mut surfaces: Vec<String> = body
                .faces()
                .map(|(f, _)| format!("{:?}", body.face_surface(f)))
                .collect();
            surfaces.sort_unstable();
            writeln!(out, "== {what}: slab surfaces").unwrap();
            for s in surfaces {
                writeln!(out, "  {s}").unwrap();
            }
            let mut edges: Vec<String> = body
                .edges()
                .map(|(e, _)| {
                    format!(
                        "{:?}",
                        body.edge(e)
                            .and_then(topo::EdgeView::certified)
                            .map(|c| format!("{:?}", c.carrier()))
                    )
                })
                .collect();
            edges.sort_unstable();
            writeln!(out, "== {what}: slab edge carriers").unwrap();
            for e in edges {
                writeln!(out, "  {e}").unwrap();
            }
        }
    }
}

/// `f64`: each verb at five members of its quantity, both routes.
#[test]
#[ignore = "a reviewer's differential: writes files, asserts nothing"]
fn review_unit_vec2_r1_f64_stored_values() {
    let (mut constructed, mut table) = (String::new(), String::new());
    for (verb, c) in VERBS {
        for q in [c, c * (1.0 + 1e-3), c * 0.937] {
            let lp = || verb_loop::<f64>(verb, q, tol());
            dump(
                &mut constructed,
                &format!("{verb} q={q:?} constructed"),
                ConstructedProfile::new(SketchPlane::xy(), vec![lp()]).validate(tol()),
            );
            dump(
                &mut table,
                &format!("{verb} q={q:?} table"),
                Profile::new(SketchPlane::xy(), vec![lp().into_loop()]).validate(tol()),
            );
        }
    }
    std::fs::write(format!("{}/f64_constructed.txt", out_dir()), constructed).unwrap();
    std::fs::write(format!("{}/f64_table.txt", out_dir()), table).unwrap();
}

fn stage(vp: Result<ValidatedProfile<S>, profile::ProfileError>) -> String {
    let profile = match vp {
        Ok(profile) => profile,
        Err(e) => return format!("validation: {e:?}"),
    };
    let side = ExtrudeSide::Along;
    let depth = S::from_f64(1.0);
    match extrude(&profile, Extrusion::Distance { depth, side }, tol()) {
        Err(e) => format!("door: {e:?}"),
        Ok(slab) => match topo::take::<S>(&std::sync::Arc::new(slab.body), tol()) {
            Err(e) => format!("finish: {e:?}"),
            Ok(_) => "finished".to_owned(),
        },
    }
}

/// `Sym<Interval>`: each verb over a narrow and a wide box on its
/// quantity, both routes: the stage reached and the session's counts.
#[test]
#[ignore = "a reviewer's differential: writes files, asserts nothing"]
fn review_unit_vec2_r1_stages_over_boxes() {
    let budget = || SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    let narrow = tol().eps() / 64.0;
    let wide = 1e-6_f64.max(1e3 * tol().eps());
    let mut out = String::new();
    for (verb, c) in VERBS {
        for (half, name) in [(narrow, "narrow"), (wide, "wide")] {
            for route in ["constructed", "table"] {
                let (got, counts) = with_session(budget(), || {
                    let q: S = Sym::param(
                        ParamSymbol::new(0x9b0),
                        Interval::from_bounds(c - half, c + half),
                    );
                    let lp: ConstructedLoop<S> = verb_loop::<S>(verb, q, tol());
                    stage(match route {
                        "constructed" => {
                            ConstructedProfile::new(SketchPlane::xy(), vec![lp]).validate(tol())
                        }
                        _ => Profile::new(SketchPlane::xy(), vec![lp.into_loop()]).validate(tol()),
                    })
                });
                let short: String = got.chars().take(170).collect();
                writeln!(
                    out,
                    "{verb} | {name} | {route} | symbolic {} numeric {} frozen {} retried {} refused {} | {short}",
                    counts.symbolic,
                    counts.numeric,
                    counts.frozen,
                    counts.retried,
                    counts.registrations_refused,
                )
                .unwrap();
            }
        }
    }
    std::fs::write(format!("{}/stages.txt", out_dir()), out).unwrap();
}

/// The far-pose bulge of `profile`'s
/// `a_far_poses_table_validates_with_its_radials_minted`, `b` its bulge.
fn far_bulge<T: profile::ArcCarrierScalar>(b: T) -> ConstructedLoop<T> {
    let w = tol();
    let l = T::from_f64;
    let p = |x: f64, y: f64| Point2::new(l(5.0e6 + 1.0e6 * x), l(5.0e6 + 1.0e6 * y));
    profile::Open
        .at(p(0.0, 0.0))
        .line_to(p(4.0, 0.0), w)
        .unwrap()
        .arc_to(profile::Bulge { p: p(4.0, 4.0), b }, w)
        .unwrap()
        .line_to(p(0.0, 4.0), w)
        .unwrap()
        .line_to(profile::Start, w)
        .unwrap()
        .loop_
}

/// The far-pose table and the far-pose constructed loop, swept: at `f64`
/// (validation, the door, the finish) and over a box on the bulge.
#[test]
#[ignore = "a reviewer's differential: writes files, asserts nothing"]
fn review_unit_vec2_r1_the_far_pose_swept() {
    const B: f64 = -3.891_660_468_318_744_5e-1;
    let mut out = String::new();
    let stage64 = |vp: Result<ValidatedProfile<f64>, profile::ProfileError>| -> String {
        let vp = match vp {
            Ok(vp) => vp,
            Err(e) => return format!("validation: {e:?}"),
        };
        let side = ExtrudeSide::Along;
        match extrude(&vp, Extrusion::Distance { depth: 1.0e6, side }, tol()) {
            Err(e) => format!("door: {e:?}"),
            Ok(slab) => match topo::take::<f64>(&std::sync::Arc::new(slab.body), tol()) {
                Err(e) => format!("finish: {e:?}"),
                Ok(_) => "finished".to_owned(),
            },
        }
    };
    for route in ["constructed", "table"] {
        let lp = far_bulge::<f64>(B);
        let got = stage64(match route {
            "constructed" => ConstructedProfile::new(SketchPlane::xy(), vec![lp]).validate(tol()),
            _ => Profile::new(SketchPlane::xy(), vec![lp.into_loop()]).validate(tol()),
        });
        let short: String = got.chars().take(400).collect();
        writeln!(out, "f64 | {route} | {short}").unwrap();
    }
    let budget = || SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    for half in [tol().eps() / 64.0, 1e-6] {
        for route in ["constructed", "table"] {
            let (got, counts) = with_session(budget(), || {
                let b: S = Sym::param(
                    ParamSymbol::new(0x9b1),
                    Interval::from_bounds(B - half, B + half),
                );
                let lp = far_bulge::<S>(b);
                stage(match route {
                    "constructed" => {
                        ConstructedProfile::new(SketchPlane::xy(), vec![lp]).validate(tol())
                    }
                    _ => Profile::new(SketchPlane::xy(), vec![lp.into_loop()]).validate(tol()),
                })
            });
            let short: String = got.chars().take(400).collect();
            writeln!(
                out,
                "box ±{half:e} | {route} | symbolic {} numeric {} frozen {} | {short}",
                counts.symbolic, counts.numeric, counts.frozen
            )
            .unwrap();
        }
    }
    std::fs::write(format!("{}/far_pose.txt", out_dir()), out).unwrap();
}

/// Whether a verb's loop read back as a table (`into_loop`) still holds
/// the directions its verb recorded: the count of segments that do.
#[test]
#[ignore = "a reviewer's differential: writes files, asserts nothing"]
fn review_unit_vec2_r1_what_into_loop_keeps() {
    let mut out = String::new();
    for (verb, c) in VERBS {
        let lp = verb_loop::<f64>(verb, c, tol());
        let recorded = lp.as_loop().directions().iter().flatten().count();
        let kept = lp.into_loop().directions().iter().flatten().count();
        writeln!(out, "{verb}: recorded {recorded}, kept by into_loop {kept}").unwrap();
    }
    std::fs::write(format!("{}/into_loop.txt", out_dir()), out).unwrap();
}
