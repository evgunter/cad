//! **A pin whose height or radius runs over a box is embedded, turned or
//! not.** Its caps are signed off its wall at the edge they share by what
//! tier 3 holds of the edge: its distance from the cap's plane, and the wall's
//! image of it from the edge. Over the family the symbolic tier proves both
//! zero, while the wall's height over the cap reads as wide as the family
//! moves, at every size of cell (`topo::injective`'s `Rests`).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::sync::Arc;

use geom::{Frame, Radius, Surface};
use geom_core::sym::with_session_rules;
use geom_core::{
    Band, Bounds, Interval, ParamSymbol, Point2, Real, RigidMotion, Sym, SymBudget, SymRules, Tol,
    UnitVec3, Vec3,
};
use profile::{Profile, RawLoop, SketchPlane};
use sweep::{ExtrudeSide, Extrusion, extrude};
use topo::clearance::{Budgets, DEFAULT_MAX_CELL_DEPTH, Embedding};

type Boxed = Sym<Interval>;

/// `centre`, over `± half` where `half` is no zero.
fn over(name: &str, centre: f64, half: f64) -> Boxed {
    if half == 0.0 {
        return Boxed::from_f64(centre);
    }
    Sym::param_over(
        ParamSymbol::new(test_utils::symbol_id(name)),
        Interval::from_bounds(centre - half, centre + half),
        centre - half,
        centre + half,
    )
}

/// A pin of radius `r` and height `h`, its axis turned `turn` about `x`.
fn pin(r: Boxed, h: Boxed, turn: f64) -> Arc<topo::AtRestBody<Boxed>> {
    let tol = Tol::witness();
    let c = Boxed::from_f64;
    let frame = RigidMotion::rotation(UnitVec3::exact_x(), c(turn)).expect("a turn");
    let rim = RawLoop::new([(
        Point2::new(r, c(0.0)),
        profile::Segment::Arc(geom_core::Arc2 {
            centre: Point2::new(c(0.0), c(0.0)),
            radius: r,
            sweep: c(core::f64::consts::TAU),
        }),
    )]);
    let disc = Profile::new(SketchPlane::from_frame(frame), vec![rim])
        .validate(tol)
        .expect("the disc");
    let along = Extrusion::straight(h, ExtrudeSide::Along);
    let pin = extrude(&disc, along, tol).expect("the pin builds").body;
    topo::take::<Boxed>(&Arc::new(pin), tol).expect("the pin finishes")
}

fn in_session(work: impl FnOnce()) {
    let budget = SymBudget {
        max_terms: 4096,
        max_degree: 128,
    };
    with_session_rules(budget, SymRules::shipped(), work);
}

const BUDGETS: Budgets = Budgets {
    max_cell_depth: DEFAULT_MAX_CELL_DEPTH,
    max_cell_pairs: 2048,
};

/// **Each pin is embedded with no pair split**: radius `0.5` or height `2`
/// over `± 1000 ε`, upright and turned about `x` by 0.3 and by an eighth of a
/// turn. Red without tier 3's two numbers: every one but the upright pin over
/// its radius spends the pair budget.
#[test]
fn a_boxed_pin_is_embedded_turned_or_not() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("a band");
    let half = 1e3 * tol.eps();
    for turn in [0.0, 0.3, core::f64::consts::FRAC_PI_4] {
        for (what, r, h) in [("radius", half, 0.0), ("height", 0.0, half)] {
            in_session(|| {
                let pin = pin(over("radius", 0.5, r), over("height", 2.0, h), turn);
                let report = topo::clearance::embedded(
                    &pin.geometric(),
                    pin.faces().map(|(f, _)| f).collect(),
                    band,
                    BUDGETS,
                );
                assert!(
                    matches!(report.verdict, Embedding::Embedded) && report.receipt.splits == 0,
                    "{what}, turned {turn}: {:?} after {} splits",
                    report.verdict,
                    report.receipt.splits
                );
            });
        }
    }
}

/// **The cap's error and the wall's stand in one sum, as tier 3 measures
/// them.** A pin whose height runs over `± 1000 ε`, its top cap's plane lifted
/// off its rim and its wall's radius grown past it, each by a part of `ε`: tier
/// 3 takes every one, as each part is within `ε`. One part alone is embedded
/// with no split. **Must refuse**: `0.6 ε` and `0.6 ε`, and `0.95 ε` and
/// `0.3 ε`. Red if tier 3 hands on no measured envelope of the wall's image
/// (both read as nothing), or no distance of the rim from the cap.
#[test]
fn a_boxed_pins_cap_and_wall_do_not_each_have_an_epsilon() {
    let tol = Tol::witness();
    let band = Band::linear(tol).expect("a band");
    for (cap, wall, embeds) in [
        (0.6, 0.0, true),
        (0.0, 0.6, true),
        (0.6, 0.6, false),
        (0.95, 0.3, false),
    ] {
        in_session(|| {
            let part = |x: f64| Boxed::from_f64(x * tol.eps());
            let pin = pin(
                Boxed::from_f64(0.5),
                over("height", 2.0, 1e3 * tol.eps()),
                0.0,
            );
            let mut body: topo::Body<Boxed> = (**pin).clone();
            let keys: Vec<_> = body.faces().map(|(_, f)| f.surface).collect();
            for key in keys {
                let moved = match body.get_surface(key).expect("a surface").clone() {
                    Surface::Plane { frame }
                        if frame.origin().z.ends().is_some_and(|z| z.lo() > 1.0) =>
                    {
                        let up = Vec3::new(part(0.0), part(0.0), part(cap));
                        Surface::Plane {
                            frame: Frame::new(frame.origin() + up, frame.axis(), frame.u_ref()),
                        }
                    }
                    Surface::Cylinder { frame, radius } => Surface::Cylinder {
                        frame,
                        radius: Radius::fixture(radius.get() + part(wall), tol),
                    },
                    bottom => bottom,
                };
                body = body
                    .with_surface_moved_for_tests(key, moved)
                    .expect("a live surface");
            }
            let of = topo::geometric(&body, tol)
                .unwrap_or_else(|e| panic!("cap {cap}, wall {wall}: tier 3, got {e:?}"));
            let faces = body.faces().map(|(f, _)| f).collect();
            let report = topo::clearance::embedded(&of, faces, band, BUDGETS);
            let embedded = matches!(report.verdict, Embedding::Embedded);
            assert_eq!(
                embedded, embeds,
                "cap {cap}, wall {wall}: {:?} after {} splits",
                report.verdict, report.receipt.splits
            );
            assert!(
                !embeds || report.receipt.splits == 0,
                "cap {cap}, wall {wall}"
            );
        });
    }
}
