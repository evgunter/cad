//! **The two-hole plate, as the tour authors it** — ERROR-DESIGN's
//! worked example, in this crate so the ceiling measurement and the
//! census can drive the SAME document the demo prints.
//!
//! It is a port, not a second design: `demos/tour/src/tolerance.rs`
//! remains the consumer-seat authoring of it (selection door and all),
//! and the numbers here are that file's constants. What this module
//! adds is a door the crate's own suites can call, so a measurement of
//! the plate's ceiling does not have to live in a demo that is not run
//! under the ε matrix.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// A `tests/` fixture door whose only consumer is the probe-gated census
// suite, so a default-feature build sees it unused. The workspace lint
// note on `unreachable_pub` covers this shape: a test binary has no
// external API, so nothing is hidden by the allow.
#![allow(dead_code)]

use crate::fixture;

use editor_core::{
    Dimension, Distribution, DocEdit, EntityKind, Formula, FreeVar, GeomPred, LoopProgram,
    MeasurePrimitive, NamePat, Node, ProfileDoc, ProfileProgram, RecipeNodeId, Selector, SitedRef,
    SurfaceKindSet, UnitSym, VarName, select_where,
};
use geom_core::Tol;

use fixture::{Recorder, len};

/// The nominal hole spacing, in metres (3.1 mm) — the tour's own.
pub(crate) const SPACING: f64 = 3.1e-3;
/// The nominal hole radius, in metres (1.25 mm).
pub(crate) const RADIUS: f64 = 1.25e-3;
/// The nominal web: `SPACING − 2·RADIUS` = 0.6 mm.
pub(crate) const WEB: f64 = SPACING - 2.0 * RADIUS;

fn param(n: &'static str) -> Formula {
    Formula::named(VarName::from_static(n), Dimension::Length)
}

/// The plate, its two holes, the web measure and its assertion.
///
/// The two tolerances are separate arguments rather than one scale
/// because their RATIO decides whether the RSS and the certified worst
/// case disagree — a modelling choice, not a size.
pub(crate) fn plate(
    spacing_half_width: f64,
    radius_sigma: f64,
    tol: Tol,
) -> (ProfileDoc, editor_core::VarId, RecipeNodeId) {
    let p = plate_with_holes(spacing_half_width, radius_sigma, tol);
    (p.doc, p.measure, p.assertion)
}

/// [`plate`], with the two holes' nodes named beside it.
pub(crate) struct Plate {
    pub(crate) doc: ProfileDoc,
    pub(crate) measure: editor_core::VarId,
    pub(crate) assertion: RecipeNodeId,
    /// Each hole's solid, in the plate's space.
    pub(crate) holes: [RecipeNodeId; 2],
}

/// [`plate`], returning its holes too.
pub(crate) fn plate_with_holes(spacing_half_width: f64, radius_sigma: f64, tol: Tol) -> Plate {
    let mut r = Recorder::new();
    let declare = |r: &mut Recorder, n: &'static str, value: f64, distribution: Distribution| {
        r.push(DocEdit::DeclareVar {
            name: VarName::from_static(n),
            def: editor_core::VarDecl::Free(FreeVar::Continuous {
                dim: Dimension::Length,
                value,
                display_unit: UnitSym::canonical_for(Dimension::Length),
                distribution: Some(distribution),
            }),
        });
    };
    declare(
        &mut r,
        "half_spacing",
        SPACING / 2.0,
        Distribution::Uniform {
            lo: -spacing_half_width,
            hi: spacing_half_width,
        },
    );
    for n in ["hole_a_r", "hole_b_r"] {
        declare(
            &mut r,
            n,
            RADIUS,
            Distribution::Normal {
                sigma: radius_sigma,
            },
        );
    }

    let plate_profile = r.insert(Node::Profile(ProfileProgram {
        loops: vec![
            LoopProgram::polygon([
                (-4.0e-3, -2.0e-3),
                (4.0e-3, -2.0e-3),
                (4.0e-3, 2.0e-3),
                (-4.0e-3, 2.0e-3),
            ])
            .expect("finite plate corners")
            .into(),
        ],
        ids: Vec::new(),
        on: None,
    }));
    let plate = r.insert(Node::Extrude {
        profile: plate_profile.into(),
        distance: len(1.0e-3),
        slide: editor_core::straight(),
    });

    let hole = |r: &mut Recorder, centre: Formula, radius: &'static str| {
        let profile = r.insert(Node::Profile(ProfileProgram {
            loops: vec![
                LoopProgram::Circle {
                    centre: [centre, len(0.0)].into(),
                    radius: param(radius),
                }
                .into(),
            ],
            ids: Vec::new(),
            on: None,
        }));
        r.insert(Node::Extrude {
            profile: profile.into(),
            distance: len(1.0e-3),
            slide: editor_core::straight(),
        })
    };
    let hole_a = hole(
        &mut r,
        Formula::sub(len(0.0), param("half_spacing")).expect("a length"),
        "hole_a_r",
    );
    let hole_b = hole(&mut r, param("half_spacing"), "hole_b_r");
    // Each hole joins the plate's space where it is drawn.
    let hole_a = r.against(plate, hole_a, &geom_core::RigidMotion::identity());
    let hole_b = r.against(plate, hole_b, &geom_core::RigidMotion::identity());

    // The wall of each hole, through the selection door the tour uses.
    let refs = {
        let ev: editor_core::Evaluation<f64> = editor_core::test_support::evaluate(
            &r.doc,
            None,
            &editor_core::CancelToken::new(),
            &editor_core::EvalOptions::default(),
            tol,
        );
        let env = r.doc.var_env::<f64>();
        let wall = |node: RecipeNodeId| {
            let mut faces = select_where(
                &ev,
                node,
                &Selector::of(NamePat::of_kind(EntityKind::Face)),
                &[GeomPred::SurfaceKind(SurfaceKindSet::just(
                    geom::SurfaceKind::Cylinder,
                ))],
                &env,
                tol,
            )
            .expect("the surface-kind atom is exact");
            faces.sort();
            assert!(!faces.is_empty(), "a hole extrude has a cylindrical wall");
            SitedRef::new(node, faces.remove(0))
        };
        vec![wall(hole_a), wall(hole_b)]
    };

    // web = distance(wall_a, wall_b) - r_a - r_b.
    let measured = r.measure(&[MeasurePrimitive::Distance { a: 0, b: 1 }], &refs);
    let radius_of = |n: &'static str| param(n);
    let web = Formula::sub(
        r.len_of(measured.outputs[0]),
        Formula::add(radius_of("hole_a_r"), radius_of("hole_b_r")).expect("Length + Length"),
    )
    .expect("Length - Length");

    let assertion = r.insert(Node::Assertion(editor_core::Claim::Value {
        value: web,
        bound: len(WEB - 1.0e-4),
        relation: editor_core::AssertionRelation::AtLeast,
    }));
    let measure = fixture::assertion_value(&r.doc, assertion);
    Plate {
        doc: r.doc,
        measure,
        assertion,
        holes: [hole_a, hole_b],
    }
}
