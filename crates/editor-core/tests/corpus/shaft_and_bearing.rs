//! Corpus document **shaft_and_bearing** — two copies made coaxial by
//! reading one `Axis` twice.
//!
//! The housing is a ring `ρ ∈ [1/2, 1]`, `y ∈ [0, 1]` revolved a full turn
//! about its own `y`. A shaft (a rectangle on the axis, revolved) and a
//! collar (a ring `ρ ∈ [1/2, 3/4]` of height `1/2`, revolved) are each
//! placed into the housing's space by one mate, its own revolve's `axis`
//! output on the housing's and its slide and spin about that axis written;
//! then all three are unioned. Every full revolve starts its seam at its
//! own `+x`, so the shaft is spun a quarter turn, which keeps its seams off
//! the housing's and the collar's. The shaft's radius is typed equal to the
//! bore's and to the collar's, so the union glues the shaft's wall to the
//! housing's bore and to the collar's, which stands on the shaft below the
//! housing.
//!
//! The scene stands beside the corpus registry
//! ([`super::stage6_beside_the_registry`]): its union is green at `f64`
//! and escalates at `Interval`, which `coincidence_door.rs` pins beside
//! its rows. So do two more, each the same three parts with one changed,
//! the places a coaxial classification needs the boolean to reach;
//! `coincidence_door.rs` pins where each stops:
//!
//! - [`rounded_mouth`]: the mouth of the bore rounded by a profile
//!   fillet, so the bore opens through a torus, and the shaft wider than
//!   the bore and narrower than its mouth, its wall crossing the torus
//!   on a circle (the site `CoaxialCylinderTorus`). Its union is green
//!   at `f64` and certifies at `Interval`, at every ε.
//! - [`with_a_ball`]: the collar a ball, its centre on the shaft's axis
//!   (the site `CoaxialSphere`), turned so no edge of the ball
//!   crosses the shaft's wall. Its union is green at `f64` and certifies
//!   at `Interval` but at ε 1e-12, where it escalates.
//!
//! A fourth, [`one_radius`], is the scene itself with the bore, the
//! shaft and the collar's bore all reading one `Length` variable,
//! [`BORE`], where [`document`] writes each coordinate its own literal.
//! [`split_bore`] is [`one_radius`] with the bore wall's two ends two
//! variables of equal value.
//! [`collar_by_values`] stands the collar where [`document`] mates it,
//! by values alone; `coincidence_door.rs` reads it for the finding's
//! edit and registers it nowhere.
//!
//! No mass pin: every body is revolved, so its volume is `π`-valued.

use editor_core::{
    Coord, Dimension, DocEdit, Formula, FreeVar, Node, ProgramStep, ProgramTarget, RecipeNodeId,
    SlotId, TargetAxis, VarDecl, VarName,
};

use crate::fixture::{len, len2, scl};

use super::{CorpusDoc, PlacePart, Recorder, Revolved, placed_in, revolved};

/// The bore's radius, meters, and the shaft's and the collar's bore.
pub const BORE_R: f64 = 0.5;
/// The housing's outer radius, meters.
pub const HOUSING_R: f64 = 1.0;
/// The housing's height, meters.
pub const HOUSING_H: f64 = 1.0;
/// The shaft's ends along the axis, meters.
pub const SHAFT_Y: (f64, f64) = (-2.0, 1.5);
/// The collar's outer radius, meters.
pub const COLLAR_R: f64 = 0.75;
/// The collar's height, meters.
pub const COLLAR_H: f64 = 0.5;
/// The collar's (or the ball's) slide along the housing's axis, meters.
pub const BELOW: f64 = -1.0;
/// The rounded mouth's fillet radius, meters.
pub const MOUTH_R: f64 = 0.125;
/// The rounded-mouth shaft's radius, meters: between the bore's and
/// the mouth's.
pub const WIDE_R: f64 = 0.5625;
/// The ball's radius, meters.
pub const BALL_R: f64 = 0.75;

/// What stands on the shaft below the housing.
#[derive(Clone, Copy)]
enum Below {
    /// A collar pressed on the shaft, mated to the housing's axis.
    Collar,
    /// A ball, its centre on the axis, placed by values.
    Ball,
    /// The collar placed where [`Self::Collar`] stands by values, no
    /// mate: its slides off the axis two literal lengths, each its own
    /// variable.
    CollarByValues,
}

/// The variable [`one_radius`]'s bore, shaft and collar bore read.
pub const BORE: &str = "bore";

/// A rectangle `ρ ∈ [inner, outer]`, `y ∈ [lo, hi]`, as a meridian.
fn rectangle(inner: &Formula, outer: &Formula, (lo, hi): (f64, f64)) -> Vec<ProgramStep<Formula>> {
    let to = |x: &Formula, y| ProgramTarget::Point([x.clone(), len(y)].into());
    vec![
        ProgramStep::Start([inner.clone(), len(lo)].into()),
        ProgramStep::LineTo(to(outer, lo)),
        ProgramStep::LineTo(to(outer, hi)),
        ProgramStep::LineTo(to(inner, hi)),
        ProgramStep::LineTo(ProgramTarget::Start),
    ]
}

/// **A copy of `body` on `housing`'s axis**: its own revolve's axis
/// output equated with the housing's, slid `by` along it and spun
/// `spin` about it.
fn on_the_axis(
    r: &mut Recorder,
    housing: Revolved,
    body: Revolved,
    (by, spin): (Formula, Formula),
) -> RecipeNodeId {
    let placed = editor_core::Placed {
        mates: vec![crate::fixture::same(body.axis(), housing.axis())],
        values: vec![(Coord::slide(TargetAxis::Y), by), (Coord::SPIN, spin)],
    };
    placed_in(r, &housing.body(), body.body(), placed)
}

/// The shaft-and-bearing corpus document.
pub fn document() -> CorpusDoc {
    scene(
        (
            "shaft_and_bearing",
            "a shaft and a collar each mated to a housing revolve's axis output, unioned",
        ),
        (
            rectangle(&len(BORE_R), &len(HOUSING_R), (0.0, HOUSING_H)),
            &[],
        ),
        &len(BORE_R),
        Below::Collar,
    )
}

/// **The scene with one radius read three times** (module docs):
/// beside the registry.
pub fn one_radius() -> CorpusDoc {
    let bore = Formula::named(VarName::from_static(BORE), Dimension::Length);
    scene(
        (
            "shaft_and_bearing_one_radius",
            "shaft_and_bearing with the bore, the shaft and the collar's bore one variable",
        ),
        (rectangle(&bore, &len(HOUSING_R), (0.0, HOUSING_H)), &[BORE]),
        &bore,
        Below::Collar,
    )
}

/// The second variable [`split_bore`]'s bore wall reads at one end.
pub const BORE2: &str = "bore2";

/// **[`one_radius`] with the housing's bore wall read from two
/// variables**: [`BORE`] at one end of its meridian leg and [`BORE2`],
/// of equal value, at the other (the top where `bore2_at_top`). The
/// revolve reads the leg as a cylinder from the two ends' values, so
/// the wall is one radius only at the current values. Beside the
/// registry, read by `coincidence_door.rs` alone.
pub fn split_bore(bore2_at_top: bool) -> CorpusDoc {
    let bore = Formula::named(VarName::from_static(BORE), Dimension::Length);
    let bore2 = Formula::named(VarName::from_static(BORE2), Dimension::Length);
    let (lo, hi) = if bore2_at_top {
        (bore.clone(), bore2)
    } else {
        (bore2, bore.clone())
    };
    let to = |x: &Formula, y| ProgramTarget::Point([x.clone(), len(y)].into());
    let housing = vec![
        ProgramStep::Start([lo, len(0.0)].into()),
        ProgramStep::LineTo(to(&len(HOUSING_R), 0.0)),
        ProgramStep::LineTo(to(&len(HOUSING_R), HOUSING_H)),
        ProgramStep::LineTo(to(&hi, HOUSING_H)),
        ProgramStep::LineTo(ProgramTarget::Start),
    ];
    scene(
        (
            "shaft_and_bearing_split_bore",
            "shaft_and_bearing_one_radius with the bore wall's two ends two variables",
        ),
        (housing, &[BORE, BORE2]),
        &bore,
        Below::Collar,
    )
}

/// **The scene with the collar placed by values** (module docs).
pub fn collar_by_values() -> CorpusDoc {
    scene(
        (
            "shaft_and_bearing_collar_by_values",
            "shaft_and_bearing with the collar placed by values, no mate",
        ),
        (
            rectangle(&len(BORE_R), &len(HOUSING_R), (0.0, HOUSING_H)),
            &[],
        ),
        &len(BORE_R),
        Below::CollarByValues,
    )
}

/// **The scene with the bore's mouth rounded** (module docs): beside
/// the registry, its union green at `f64` and certified at `Interval`.
pub fn rounded_mouth() -> CorpusDoc {
    scene(
        (
            "shaft_and_bearing_rounded",
            "shaft_and_bearing with the bore's mouth a torus the shaft crosses",
        ),
        (
            vec![
                ProgramStep::Start(len2([HOUSING_R, 0.0]).into()),
                ProgramStep::LineTo(ProgramTarget::Point(len2([HOUSING_R, HOUSING_H]).into())),
                ProgramStep::Toward {
                    dx: scl(-1.0),
                    dy: scl(0.0),
                },
                ProgramStep::Fillet(len(MOUTH_R)),
                ProgramStep::Toward {
                    dx: scl(0.0),
                    dy: scl(-1.0),
                },
                ProgramStep::FarEndTo(len2([BORE_R, 0.0]).into()),
                ProgramStep::LineTo(ProgramTarget::Start),
            ],
            &[],
        ),
        &len(WIDE_R),
        Below::Collar,
    )
}

/// **The scene with a ball for the collar** (module docs): beside the
/// registry, its union green at `f64` and certified at `Interval` but at
/// ε 1e-12.
pub fn with_a_ball() -> CorpusDoc {
    scene(
        (
            "shaft_and_bearing_ball",
            "shaft_and_bearing with a ball on the shaft, its centre on the axis",
        ),
        (
            rectangle(&len(BORE_R), &len(HOUSING_R), (0.0, HOUSING_H)),
            &[],
        ),
        &len(BORE_R),
        Below::Ball,
    )
}

/// The housing whose meridian is `housing`, a shaft of radius `shaft_r`
/// and what stands on it `below`, unioned, each of `declared` a
/// `Length` variable at the bore's radius.
fn scene(
    (name, about): (&'static str, &'static str),
    (housing, declared): (Vec<ProgramStep<Formula>>, &[&'static str]),
    shaft_r: &Formula,
    below: Below,
) -> CorpusDoc {
    let mut r = Recorder::new();
    for &name in declared {
        r.push(DocEdit::DeclareVar {
            name: VarName::from_static(name),
            def: VarDecl::Free(FreeVar::continuous(Dimension::Length, BORE_R)),
        });
    }
    let housing = revolved(&mut r, housing);
    let shaft = revolved(&mut r, rectangle(&len(0.0), shaft_r, SHAFT_Y));
    let quarter = Formula::turn_over(4).expect("a quarter turn");
    let shaft_copy = on_the_axis(
        &mut r,
        housing,
        shaft,
        (Formula::zero(Dimension::Length), quarter),
    );
    let zero = || Formula::zero(Dimension::Length);
    let (third, third_copy) = match below {
        Below::Collar => {
            let collar = revolved(&mut r, rectangle(shaft_r, &len(COLLAR_R), (0.0, COLLAR_H)));
            let below = (len(BELOW), Formula::zero(Dimension::Angle));
            (collar, on_the_axis(&mut r, housing, collar, below))
        }
        Below::CollarByValues => {
            let collar = revolved(&mut r, rectangle(shaft_r, &len(COLLAR_R), (0.0, COLLAR_H)));
            let none = || Formula::zero(Dimension::Angle);
            let by_values = editor_core::Placed {
                mates: Vec::new(),
                values: vec![
                    (Coord::slide(TargetAxis::X), len(0.0)),
                    (Coord::slide(TargetAxis::Y), len(BELOW)),
                    (Coord::slide(TargetAxis::Z), len(0.0)),
                    (Coord::Spin(Some(TargetAxis::X)), none()),
                    (Coord::Spin(Some(TargetAxis::Y)), none()),
                    (Coord::Spin(Some(TargetAxis::Z)), none()),
                ],
            };
            (
                collar,
                placed_in(&mut r, &housing.body(), collar.body(), by_values),
            )
        }
        Below::Ball => {
            let ball = revolved(
                &mut r,
                vec![
                    ProgramStep::Start(len2([0.0, -BALL_R]).into()),
                    ProgramStep::ArcTo(editor_core::ProgramArcData::Bulge {
                        target: ProgramTarget::Point(len2([0.0, BALL_R]).into()),
                        b: scl(1.0),
                    }),
                    ProgramStep::LineTo(ProgramTarget::Start),
                ],
            );
            // Its poles across the axis and its seam circle square to
            // it: its own `x`, `y`, `z` along the housing's `z`, `x`,
            // `y`, a quarter turn back about `x`, then about `y`.
            let back =
                || Formula::neg(Formula::turn_over(4).expect("a quarter turn")).expect("negates");
            let across = editor_core::Placed {
                mates: Vec::new(),
                values: vec![
                    (Coord::slide(TargetAxis::X), zero()),
                    (Coord::slide(TargetAxis::Y), len(BELOW)),
                    (Coord::slide(TargetAxis::Z), zero()),
                    (Coord::Spin(Some(TargetAxis::X)), back()),
                    (Coord::Spin(Some(TargetAxis::Y)), back()),
                    (
                        Coord::Spin(Some(TargetAxis::Z)),
                        Formula::zero(Dimension::Angle),
                    ),
                ],
            };
            (
                ball,
                placed_in(&mut r, &housing.body(), ball.body(), across),
            )
        }
    };
    let whole = r.insert(Node::Union {
        members: editor_core::Bodies::spelled(vec![
            editor_core::BodyRead::plain(housing.body()),
            shaft_copy.into(),
            third_copy.into(),
        ]),
    });
    r.place_part(whole);

    CorpusDoc {
        name,
        about,
        edits: Some(r.edits),
        doc: r.doc,
        result: Some(whole),
        pin: None, // revolved: π-valued
        // The third part's revolve turns its full turn again: the
        // housing and the shaft are reused.
        bump: DocEdit::SetParam {
            node: third.revolve,
            slot: SlotId::RevolveAngle,
            value: Formula::turn_over(1).expect("a full turn").into(),
            fresh: Vec::new(),
        },
        bump_root: third.revolve,
    }
}
