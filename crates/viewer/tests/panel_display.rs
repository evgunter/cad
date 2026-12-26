//! **How the panel WRITES a number, as values rather than as pixels.**
//!
//! The display decisions land in `props` and in the pure functions the
//! panel reads it through, and each is a function of a document, so
//! each is asserted here rather than looked at:
//!
//! * a node's rows are its slots, the line a revolve turns about
//!   included (`props::slot_rows`),
//! * a value is shown in the unit its literal — or, for a document
//!   variable, its DECLARATION — remembers, and authored back through
//!   the same factor (`rendering_unit` / `in_written` / `from_written`),
//!   stepped by a tick in that same unit (`app::FieldWriting`),
//! * a `range?` reading is written in the unit the variable is declared
//!   in (`RangeReading`),
//! * changing the unit and changing the number are separate operations,
//!   and neither performs the other (`SetSlotUnit` vs `SetSlot`),
//! * and the ONE value field says the number without the unit, shows a
//!   driven slot's value and opens its edit on the source, and routes
//!   typed text to the door it means (`field_text` / `field_source` /
//!   `field_edit`).
//!
//! The pixels are not tested here and are not the claim; what is
//! claimed is that the panel is drawing from the right numbers.

// Panicking is a test's failure mechanism (workspace lint note).
#![allow(clippy::expect_used)]
#![allow(clippy::panic)]

use crate::common;

use pncad::document::{
    Dimension, Doc, DocEdit, Formula, FreeVar, LineMove, Node, ProfileProgram, RecipeNodeId,
    SketchAxis, SlotId, VarName,
};
use pncad::geom_core::Tol;
use pncad::prelude::{DEG, IN, MM, PI, RAD};
use pncad::quantity::{UnitDef, WrittenLength, unit_by_symbol};
use viewer::props::{
    self, MemberValues, Notation, Reading, SlotRow, SlotUnitFault, SlotValue, from_written,
    in_written, rendering_unit,
};
use viewer::session::{DocSession, RangeTarget, Refusal, Selection, SessionOp};

/// A document holding one revolve of a square — four slots: its axis
/// line's two slides and spin, and its angle.
fn revolve_doc(tol: Tol) -> (Doc<ProfileProgram>, pncad::document::RecipeNodeId) {
    let doc: Doc<ProfileProgram> = Doc::empty_derived("panel-display", tol);
    let (doc, profile) = common::square_profile(&doc, 0.01, tol);
    common::inserted(
        &doc,
        Node::Revolve {
            profile: profile.into(),
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [common::len(0.02), common::len(0.0)],
                Formula::turn_over(4).expect("a quarter turn"),
            )
            .into(),
            angle: common::ang(core::f64::consts::TAU),
        },
        tol,
    )
}

/// **A node's rows are its slots, one apiece, in the vocabulary's own
/// order**: a revolve's say the line it turns about before its own angle,
/// each by its label, and nothing is invented, dropped or repeated.
#[test]
fn a_revolves_rows_are_its_axis_line_and_its_angle() {
    let tol = Tol::witness();
    let (doc, revolve) = revolve_doc(tol);
    let rows = props::slot_rows(&doc, revolve);
    let said: Vec<(SlotId, &str)> = rows
        .iter()
        .map(|row| (row.slot, row.label.as_str()))
        .collect();
    assert_eq!(
        said,
        [
            (SlotId::AxisLine(LineMove::SlideX), "axis slide x"),
            (SlotId::AxisLine(LineMove::SlideY), "axis slide y"),
            (SlotId::AxisLine(LineMove::Spin), "axis spin"),
            (SlotId::RevolveAngle, "revolve angle"),
        ]
    );
    assert_eq!(
        rows[0].value,
        Ok(viewer::Reading::One(SlotValue::Continuous(0.02)))
    );
}

/// **An extrude's rows are its depth and its two slides**, one apiece, in
/// that order.
#[test]
fn an_extrudes_rows_are_its_depth_and_its_two_slides() {
    let (doc, _profile, extrude) = common::parametric_plate(Tol::witness());
    let rows = props::slot_rows(&doc, extrude);
    let said: Vec<(SlotId, &str)> = rows
        .iter()
        .map(|row| (row.slot, row.label.as_str()))
        .collect();
    assert_eq!(
        said,
        [
            (SlotId::Distance, "distance"),
            (SlotId::Slide(SketchAxis::X), "slide x"),
            (SlotId::Slide(SketchAxis::Y), "slide y"),
        ]
    );
}

/// **What a revolve reads, in words, for each form of its axis**: the
/// profile's own axis where the line is one moved, the profile where it
/// runs along a piece, and a piece that has gone where an edit dropped
/// it. Never a deleted node: the profile is there in all three.
#[test]
fn a_revolves_axis_is_never_said_to_read_a_deleted_node() {
    use pncad::document::{DrawnPiece, OperandSlot, Pose2Def, SlotValue};
    use pncad::select::PieceRole;
    use viewer::relations::{Seat, UNDRAWN, relations};
    let tol = Tol::witness();
    let (doc, revolve) = revolve_doc(tol);
    let [profile] = doc.upstream(revolve)[..] else {
        panic!("a moved axis reads nothing beyond the profile")
    };
    let said = |doc: &Doc<ProfileProgram>| -> Vec<(Seat, Vec<String>)> {
        relations(doc, doc.read_index(), revolve, &Default::default())
            .reads
            .iter()
            .map(|row| {
                let words = row.entries.iter().map(|at| at.said().to_string());
                (row.seat, words.collect())
            })
            .collect()
    };
    // The profile, as its own seat says it.
    let named = said(&doc)[0].1[0].clone();
    let rows = |line: &str| {
        vec![
            (Seat::Operand(OperandSlot::Profile), vec![named.clone()]),
            (Seat::Operand(OperandSlot::AxisLine), vec![line.to_owned()]),
        ]
    };
    assert_eq!(said(&doc), rows("starts from the profile's x axis"));
    let arrows = |doc: &Doc<ProfileProgram>| {
        viewer::graph::RecipeGraph::of(doc, None, &viewer::parts::PartFiles::default())
            .arrows()
            .filter(|arrow| (arrow.from, arrow.to) == (profile, revolve))
            .count()
    };
    assert_eq!(arrows(&doc), 1);

    let Some(Node::Profile(program)) = doc.node(profile) else {
        panic!("the profile")
    };
    let loops = program.loops.iter().map(|lp| lp.authored()).collect();
    let ids = program.ids.clone();
    let along = Pose2Def::along(DrawnPiece {
        step: ids[0][1],
        role: PieceRole::Leg,
        member: Vec::new(),
    });
    let (doc, _) = common::edited(
        &doc,
        DocEdit::SetParam {
            node: revolve,
            slot: SlotId::Operand(OperandSlot::AxisLine),
            value: SlotValue::Read(along.into()),
            fresh: Vec::new(),
        },
        tol,
    );
    assert_eq!(said(&doc), rows(&format!("a side of {named}")));
    assert_eq!(arrows(&doc), 1, "the two seats read one profile, one arrow");

    let kept = ids[0]
        .iter()
        .enumerate()
        .map(|(at, &id)| (at != 1).then_some(id))
        .collect();
    let (doc, _) = common::edited(
        &doc,
        DocEdit::SetProgram {
            node: profile,
            loops,
            ids: vec![kept],
            fresh: Vec::new(),
        },
        tol,
    );
    assert_eq!(said(&doc), rows(UNDRAWN));
}

/// **The written unit is the literal's own, and the canonical fallback
/// is a real row rather than "no unit".**
#[test]
fn a_slot_is_written_in_the_unit_its_literal_remembers() {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("panel-units", tol);
    let (doc, profile) = common::square_profile(&doc, 0.04, tol);
    let (doc, extrude) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len_mm(0.008),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let rows = props::slot_rows(&doc, extrude);
    let row = rows.first().expect("the extrude has a distance");
    assert_eq!(row.unit, Some(MM.def()), "the stored unit is remembered");
    let unit = rendering_unit(row.dimension, row.unit, Notation::DEFAULT).expect("a length row");
    assert_eq!(unit, MM.def());
    // 0.008 m shown as 8 mm — and back to the identical bits.
    let shown = in_written(0.008, unit);
    assert!((shown - 8.0).abs() < 1e-12, "shown as {shown}");
    assert_eq!(from_written(shown, unit).to_bits(), 0.008_f64.to_bits());

    // A literal authored canonically NAMES the canonical row rather
    // than remembering nothing: `m`'s factor is exactly 1.0, so the
    // number shown is the number stored, and the row says which unit
    // that is instead of leaving a reader to decide.
    let (doc, plain) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len(0.008),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let rows = props::slot_rows(&doc, plain);
    let row = rows.first().expect("the extrude has a distance");
    assert_eq!(
        row.unit.map(|u| u.symbol()),
        Some("m"),
        "a literal always names its notation"
    );
    let unit = rendering_unit(row.dimension, row.unit, Notation::DEFAULT);
    assert_eq!(unit.map(|u| u.symbol()), Some("m"));
    assert_eq!(
        in_written(0.008, unit.expect("a length row")).to_bits(),
        0.008_f64.to_bits()
    );

    // `None` reaches `rendering_unit` only for a value NOBODY WROTE — a
    // slot driven by an expression — and the unit chosen there is the
    // WORKING notation's: half turns by default, and whatever the
    // person reading has picked otherwise.
    let unit = rendering_unit(Dimension::Angle, None, Notation::DEFAULT);
    assert_eq!(unit.map(|u| u.symbol()), Some("pi rad"));
    let shown = in_written(core::f64::consts::TAU, unit.expect("an angle row"));
    assert!((shown - 2.0).abs() < 1e-15, "a full turn shown as {shown}");
    let degrees = Notation {
        length: MM,
        angle: DEG,
    };
    assert_eq!(
        rendering_unit(Dimension::Angle, None, degrees).map(|u| u.symbol()),
        Some("deg")
    );
    assert_eq!(
        rendering_unit(Dimension::Length, None, degrees).map(|u| u.symbol()),
        Some("mm")
    );
    assert_eq!(
        rendering_unit(Dimension::Length, Some(IN.def()), degrees).map(|u| u.symbol()),
        Some("in"),
        "and a literal's own unit wins over it"
    );

    // Half-turns are still a row a user can PICK — the notation this
    // editor says angles in, and the creation forms' angle default. It
    // is now named by the literal rather than supplied by the reader.
    let turn = Formula::literal_with_unit(core::f64::consts::TAU, Dimension::Angle, PI.def())
        .expect("a full turn in half-turns");
    let unit = turn.display_unit().expect("a literal names its unit");
    assert_eq!(unit.symbol(), "pi rad");
    assert!((in_written(core::f64::consts::TAU, unit) - 2.0).abs() < 1e-12);

    // A Scalar names the DIMENSIONLESS row: the empty symbol, factor
    // exactly 1.0. It is a row so that no literal has to decline to
    // name a notation, and it is the only unit a scalar has.
    let dimensionless =
        rendering_unit(Dimension::Scalar, None, Notation::DEFAULT).expect("the dimensionless row");
    assert_eq!(dimensionless.symbol(), "");
    assert_eq!(dimensionless.factor(), 1.0);
    assert_eq!(
        common::scl(0.5).display_unit().map(|u| u.symbol()),
        Some(""),
        "a scalar literal names it too"
    );
    assert_eq!(props::unit_options(Dimension::Scalar), [dimensionless]);
    // A Count has no unit at all: an instance count is a number, and
    // the table has no row for it.
    assert_eq!(
        rendering_unit(Dimension::Count, None, Notation::DEFAULT),
        None
    );
    assert!(props::unit_options(Dimension::Count).is_empty());
}

/// The picker's options are the closed table's rows OF THAT DIMENSION,
/// read from the table rather than listed here — so a unit added to
/// `quantity` is offered the day it lands, and no dimension is ever
/// offered another's units.
#[test]
fn the_unit_options_are_the_tables_rows_of_that_dimension() {
    let lengths: Vec<&str> = props::unit_options(Dimension::Length)
        .iter()
        .map(|u| u.symbol())
        .collect();
    let angles: Vec<&str> = props::unit_options(Dimension::Angle)
        .iter()
        .map(|u| u.symbol())
        .collect();
    for row in pncad::quantity::UNITS {
        // The dimensionless row is a `Scalar`'s only unit; that a
        // picker offers nothing for it is the chooser's rule
        // (`widgets::unit_choices`), not the table's.
        if row.quantity() == pncad::quantity::UnitQuantity::Scalar {
            assert_eq!(row.symbol(), "");
            assert_eq!(props::unit_options(Dimension::Scalar), [row]);
            continue;
        }
        let listed = lengths.contains(&row.symbol()) || angles.contains(&row.symbol());
        assert!(listed, "{} is offered nowhere", row.symbol());
        assert!(
            !(lengths.contains(&row.symbol()) && angles.contains(&row.symbol())),
            "{} is offered under both dimensions",
            row.symbol()
        );
    }
    assert!(angles.contains(&"pi rad"), "the half-turn row is offered");
    assert!(!lengths.contains(&"deg"));
}

/// **Editing the number does not rewrite how the number is written.**
///
/// The rule `slot_edit` exists to keep: a drag that canonicalized the
/// literal would lose the user's chosen notation silently, once, on the
/// first touch.
#[test]
fn a_value_edit_keeps_the_slots_rendering_unit() {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("panel-unit-keep", tol);
    let (doc, profile) = common::square_profile(&doc, 0.04, tol);
    let (doc, extrude) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len_mm(0.008),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    session.perform(SessionOp::Select(Selection::Node(extrude)));
    let outcome = session.perform(SessionOp::SetSlot {
        node: extrude,
        slot: SlotId::Distance,
        value: SlotValue::Continuous(0.012),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let row = props::slot_rows(session.doc(), extrude)
        .into_iter()
        .next()
        .expect("the distance row");
    assert_eq!(
        row.value,
        Ok(viewer::Reading::One(SlotValue::Continuous(0.012)))
    );
    assert_eq!(row.unit, Some(MM.def()), "still written in mm");

    // And a gesture, which captures the unit when it opens rather than
    // re-reading the scratch document its own previews are writing.
    session.perform(SessionOp::BeginGesture {
        node: extrude,
        slot: SlotId::Distance,
    });
    session.perform(SessionOp::PreviewGesture {
        node: extrude,
        slot: SlotId::Distance,
        value: 0.02,
    });
    let outcome = session.perform(SessionOp::CommitGesture {
        node: extrude,
        slot: SlotId::Distance,
    });
    assert_eq!(outcome.committed.len(), 1, "one edit per gesture");
    let row = props::slot_rows(session.doc(), extrude)
        .into_iter()
        .next()
        .expect("the distance row");
    assert_eq!(
        row.value,
        Ok(viewer::Reading::One(SlotValue::Continuous(0.02)))
    );
    assert_eq!(row.unit, Some(MM.def()), "a drag does not canonicalize");
}

/// **Changing how it is written moves no bits.**
///
/// The half-turn row is the case that makes the point: 90° and 0.5π are
/// the same canonical value, so the ONLY thing that distinguishes them
/// is the stored notation — which is why rewriting the notation must
/// not touch the value.
#[test]
fn changing_the_display_unit_leaves_the_value_bit_identical() {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("panel-unit-switch", tol);
    let (doc, profile) = common::square_profile(&doc, 0.04, tol);
    let (doc, placed) = common::inserted(
        &doc,
        Node::Revolve {
            profile: profile.into(),
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::X,
                [
                    Formula::zero(Dimension::Length),
                    Formula::zero(Dimension::Length),
                ],
                Formula::turn_over(4).expect("a quarter turn"),
            )
            .into(),
            angle: Formula::literal_with_unit(
                core::f64::consts::FRAC_PI_2,
                Dimension::Angle,
                DEG.def(),
            )
            .expect("a right angle"),
        },
        tol,
    );
    let before = props::slot_rows(&doc, placed)
        .into_iter()
        .find(|row| row.slot == SlotId::RevolveAngle)
        .expect("the sweep angle");
    assert_eq!(before.unit, Some(DEG.def()));

    let mut session = DocSession::inline(doc, tol);
    let outcome = session.perform(SessionOp::SetSlotUnit {
        node: placed,
        slots: vec![SlotId::RevolveAngle],
        unit: PI.def(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    assert_eq!(outcome.committed.len(), 1, "one edit, one undo step");
    let after = props::slot_rows(session.doc(), placed)
        .into_iter()
        .find(|row| row.slot == SlotId::RevolveAngle)
        .expect("the sweep angle");
    assert_eq!(after.unit, Some(PI.def()), "written in half-turns now");
    let radians = after
        .value
        .clone()
        .expect("a value")
        .one()
        .expect("one value")
        .as_f64();
    assert_eq!(
        radians.to_bits(),
        before
            .value
            .expect("a value")
            .one()
            .expect("one value")
            .as_f64()
            .to_bits(),
        "the notation moved; the value did not"
    );
    // And that notation is what the user asked for: a right angle,
    // written as half a π.
    let shown = in_written(
        radians,
        rendering_unit(after.dimension, after.unit, Notation::DEFAULT).expect("an angle row"),
    );
    assert!((shown - 0.5).abs() < 1e-15, "shown as {shown}");

    // There is no "clear the notation" spelling: the canonical unit is
    // named by naming it, so moving a literal back to radians is the
    // same kind of edit as moving it to degrees.
    session.perform(SessionOp::SetSlotUnit {
        node: placed,
        slots: vec![SlotId::RevolveAngle],
        unit: RAD.def(),
    });
    let after = props::slot_rows(session.doc(), placed)
        .into_iter()
        .find(|row| row.slot == SlotId::RevolveAngle)
        .expect("the sweep angle");
    assert_eq!(
        after.unit.map(|u| u.symbol()),
        Some("rad"),
        "the literal now names radians, rather than declining to name anything"
    );
    assert_eq!(
        rendering_unit(after.dimension, after.unit, Notation::DEFAULT).map(|u| u.symbol()),
        Some("rad"),
        "and the panel renders what the literal says, with nothing to infer"
    );
}

/// **Several slots re-noted by one operation are one undo step**, and
/// none is where one refuses: a revolve's axis point, both coordinates in
/// centimetres, then with its angle, which no length unit writes.
#[test]
fn one_unit_change_of_several_slots_is_one_step_or_none() {
    use pncad::quantity::CM;
    let tol = Tol::witness();
    let mut session = DocSession::inline(Doc::empty_derived("panel-units", tol), tol);
    let profile = common::session_insert(
        &mut session,
        SessionOp::AddProfile {
            loops: vec![common::circle_at([0.02, 0.0], 0.005).into()],
        },
    );
    let revolve = common::session_insert(
        &mut session,
        SessionOp::AddRevolve {
            profile,
            axis: pncad::document::Pose2Def::moved(
                pncad::document::SketchAxis::Y,
                [common::len(0.001), common::len(0.001)],
                common::ang(0.0),
            ),
            angle: common::ang(core::f64::consts::TAU),
        },
    );
    let point = [LineMove::SlideX, LineMove::SlideY].map(SlotId::AxisLine);
    let units = |session: &DocSession| {
        let rows = props::slot_rows(session.committed_doc(), revolve);
        point.map(|slot| rows.iter().find(|row| row.slot == slot).map(|row| row.unit))
    };
    let (before, steps) = (units(&session), session.history().len());
    let to_cm = |slots: Vec<SlotId>| SessionOp::SetSlotUnit {
        node: revolve,
        slots,
        unit: CM.def(),
    };
    let refused = session.perform(to_cm(vec![point[0], SlotId::RevolveAngle]));
    assert!(matches!(refused.refusal, Some(Refusal::SlotUnit(_))));
    assert_eq!(units(&session), before, "a refusal writes neither");
    let out = session.perform(to_cm(point.to_vec()));
    assert!(out.refusal.is_none(), "{:?}", out.refusal);
    assert_eq!(units(&session), [Some(Some(CM.def())); 2]);
    assert_eq!(session.history().len(), steps + 1, "one step");
    session.perform(SessionOp::Undo);
    assert_eq!(units(&session), before, "which one undo takes back");
}

/// The two typed refusals a unit change can raise, each named rather
/// than swallowed: a computed slot has no authored notation, and a unit
/// of the wrong dimension is not a unit for that slot.
#[test]
fn a_unit_change_refuses_typed_on_a_computed_slot_and_a_foreign_unit() {
    let tol = Tol::witness();
    let (doc, _profile, extrude) = common::parametric_plate(tol);
    // The parametric fixture's distance is DRIVEN by `thickness`.
    let fault = props::slot_unit_edit(&doc, extrude, SlotId::Distance, MM.def())
        .expect_err("a computed slot has no written unit");
    assert!(
        matches!(fault, SlotUnitFault::NotALiteral { .. }),
        "{fault:?}"
    );

    let mut session = DocSession::inline(doc, tol);
    let outcome = session.perform(SessionOp::SetSlotUnit {
        node: extrude,
        slots: vec![SlotId::Distance],
        unit: MM.def(),
    });
    assert!(matches!(outcome.refusal, Some(Refusal::SlotUnit(_))));
    assert!(outcome.committed.is_empty(), "a refusal commits nothing");

    // A degree is not a length. Asserted through the table's own row so
    // the test does not depend on a `UnitDef` this crate built.
    let deg: UnitDef = unit_by_symbol("deg").expect("deg is a table row");
    let doc: Doc<ProfileProgram> = Doc::empty_derived("panel-unit-refuse", tol);
    let (doc, profile) = common::square_profile(&doc, 0.04, tol);
    let (doc, plain) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len(0.008),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let fault = props::slot_unit_edit(&doc, plain, SlotId::Distance, deg)
        .expect_err("a length is not written in degrees");
    assert!(
        matches!(fault, SlotUnitFault::Dimension { .. }),
        "{fault:?}"
    );
    // And a slot the node does not carry.
    let fault = props::slot_unit_edit(&doc, plain, SlotId::Radius, MM.def())
        .expect_err("an extrude has no radius");
    assert!(
        matches!(fault, SlotUnitFault::NoExpression { .. }),
        "{fault:?}"
    );
    let _ = DocEdit::<ProfileProgram>::DeleteNode { id: plain };
}

/// **The value field says the number, and the picker says the unit.**
///
/// The two sat adjacent saying the same thing, which is what Ev's
/// report was about; the field is the half that gives it up, because
/// the picker is also the door that CHANGES the unit.
#[test]
fn the_field_shows_a_bare_literals_number_without_its_unit() {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("panel-field", tol);
    let (doc, profile) = common::square_profile(&doc, 0.04, tol);
    let (doc, extrude) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len_mm(0.008),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let row = props::slot_rows(&doc, extrude)
        .into_iter()
        .next()
        .expect("the distance row");
    assert_eq!(common::literal_field_text(&row, Notation::DEFAULT), "8");
    assert_eq!(
        rendering_unit(row.dimension, row.unit, Notation::DEFAULT),
        Some(MM.def())
    );
    // The SOURCE the row carries is the whole literal, unit and all —
    // it is what the expression door would read back — but that is not
    // what a literal's field shows.
    assert_eq!(row.source.as_deref(), Some("8 mm"));
}

/// **A DRIVEN slot's field shows the value its expression equals, and
/// its edit opens on the source.** The value is bounded by its type
/// and the source by nothing, and the field sits in a row that does
/// not wrap; the source is what an edit revises.
#[test]
fn the_field_shows_a_driven_slots_value_and_edits_its_source() {
    let tol = Tol::witness();
    let (doc, _profile, extrude) = common::parametric_plate(tol);
    let mut session = DocSession::inline(doc, tol);
    let outcome = session.perform(SessionOp::SetSlotExpression {
        node: extrude,
        slot: SlotId::Distance,
        text: "thickness * 2.0 + 1 mm".to_owned(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let row = props::slot_rows(session.doc(), extrude)
        .into_iter()
        .find(|row| row.slot == SlotId::Distance)
        .expect("the distance row");
    let value = row
        .value
        .as_ref()
        .expect("the expression evaluates")
        .one()
        .expect("one value")
        .as_f64();
    let shown =
        props::field_text(&row, session.notation()).expect("a driven row shows its reading");
    assert_eq!(
        shown,
        props::computed_text(Dimension::Length, value, Notation::DEFAULT),
        "the field shows the value, in the working notation a driven row is written in"
    );
    assert!(shown.ends_with(" m"), "and names that notation: {shown}");
    session.set_notation(Notation {
        length: MM,
        ..Notation::DEFAULT
    });
    let shown =
        props::field_text(&row, session.notation()).expect("a driven row shows its reading");
    assert_eq!(
        shown,
        props::written_text(value, MM.def()),
        "and re-reads in the notation the person switched to"
    );
    assert!(shown.ends_with(" mm"), "{shown}");
    assert_eq!(
        props::field_source(&row).as_deref(),
        Some("thickness * 2.0 + 1 mm"),
        "and its edit opens on the source"
    );
    assert_eq!(row.source.as_deref(), Some("thickness * 2.0 + 1 mm"));
}

/// **What typed text MEANS**, which is the whole of the single field's
/// contract: bare digits are a number and everything else is source.
#[test]
fn the_field_reads_digits_as_a_number_and_everything_else_as_source() {
    use props::FieldEdit;
    assert_eq!(props::field_edit("8"), FieldEdit::Number(8.0));
    assert_eq!(props::field_edit(" 8.5 "), FieldEdit::Number(8.5));
    assert_eq!(props::field_edit("-4"), FieldEdit::Number(-4.0));
    assert_eq!(props::field_edit("1e-3"), FieldEdit::Number(1e-3));
    assert_eq!(props::field_edit(""), FieldEdit::Empty);
    assert_eq!(props::field_edit("   "), FieldEdit::Empty);
    for source in ["25 in", "thickness", "8 * 2", "-w", "sin(30 deg)", "8mm"] {
        assert_eq!(
            props::field_edit(source),
            FieldEdit::Expression(source.to_owned()),
            "{source}"
        );
    }
}

/// **The unit-authoring rule, end to end.** A typed literal that
/// carries a unit is authoring the notation as well as the number, and
/// it does so through the ONE door that already has those semantics —
/// so the field and the picker agree afterwards without either being
/// told about the other.
#[test]
fn a_typed_literal_with_a_unit_authors_the_display_unit_too() {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("panel-field-unit", tol);
    let (doc, profile) = common::square_profile(&doc, 0.04, tol);
    let (doc, extrude) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len_mm(0.008),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    // `25 in` is not a number, so the field routes it to the
    // expression door — where the parser's own literal semantics both
    // convert it and remember the unit.
    assert_eq!(
        props::field_edit("25 in"),
        props::FieldEdit::Expression("25 in".to_owned())
    );
    let outcome = session.perform(SessionOp::SetSlotExpression {
        node: extrude,
        slot: SlotId::Distance,
        text: "25 in".to_owned(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let row = props::slot_rows(session.doc(), extrude)
        .into_iter()
        .next()
        .expect("the distance row");
    assert_eq!(
        row.unit.map(|u| u.symbol()),
        Some("in"),
        "the picker now says what the field said"
    );
    assert_eq!(common::literal_field_text(&row, Notation::DEFAULT), "25");
    assert_eq!(
        row.driver,
        props::SlotDriver::Literal,
        "still a bare number"
    );
    assert_eq!(
        row.value,
        Ok(viewer::Reading::One(SlotValue::Continuous(25.0 * 0.0254)))
    );

    // And a bare number typed after it leaves that notation alone —
    // the numeric door re-attaches the stored unit, exactly as before.
    let outcome = session.perform(SessionOp::SetSlot {
        node: extrude,
        slot: SlotId::Distance,
        value: SlotValue::of(Dimension::Length, from_written(2.0, IN.def()))
            .expect("a finite length is a value"),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let row = props::slot_rows(session.doc(), extrude)
        .into_iter()
        .next()
        .expect("the distance row");
    assert_eq!(row.unit.map(|u| u.symbol()), Some("in"));
    assert_eq!(common::literal_field_text(&row, Notation::DEFAULT), "2");
}

/// **A variable declared in millimetres reads in millimetres**, and a
/// number authored against that row lands as the millimetres it says.
///
/// The row is the panel's whole account of a document variable, so
/// this is the claim a canonical-unit row breaks: `50 mm` shown as
/// `0.05` is the panel saying metres about a variable nobody wrote in
/// metres. The value that CROSSES `props` stays canonical either way —
/// the conversion is the field's, the same one a slot's does.
///
/// What is asserted HERE is the half `props` answers: the row carries
/// the declaration's notation, and writing a number through the
/// value-only door does not rewrite it. The field's arithmetic over
/// that row is `viewer::app`'s and is asserted in
/// `a_parameter_field_is_written_the_way_its_declaration_says` below.
#[test]
fn a_millimetre_parameter_reads_and_authors_in_millimetres() {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("panel-param-unit", tol);
    let name = VarName::from_static("base_r");
    let (doc, _) = common::edited(
        &doc,
        DocEdit::DeclareVar {
            name: name.clone(),
            def: pncad::document::VarDecl::Free(FreeVar::written_length(WrittenLength::in_unit(
                50.0, MM,
            ))),
        },
        tol,
    );
    let mut session = DocSession::inline(doc, tol);
    let row = |session: &DocSession| {
        props::variable_rows(session.doc())
            .into_iter()
            .find(|row| row.label.name() == Some(&name))
            .expect("the variable row")
    };

    let before = row(&session);
    let unit = rendering_unit(before.dimension, before.unit, Notation::DEFAULT)
        .expect("a length variable");
    assert_eq!(
        unit.symbol(),
        "mm",
        "the row is written in what declared it"
    );
    assert_eq!(
        before.value,
        SlotValue::Continuous(0.05),
        "stored canonical"
    );

    // A value edit through the panel's own door: the number moves, the
    // notation beside it does not.
    let outcome = session.perform(SessionOp::SetVariable {
        var: common::var_of(session.committed_doc(), name.as_str()),
        value: SlotValue::of(before.dimension, from_written(60.0, unit))
            .expect("a finite angle is a value"),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let after = row(&session);
    assert_eq!(
        rendering_unit(after.dimension, after.unit, Notation::DEFAULT).map(|u| u.symbol()),
        Some("mm"),
        "writing a number does not rewrite how the number is written"
    );
    assert_eq!(after.value, SlotValue::Continuous(0.06));
}

/// A `Count` variable names no unit — an instance count is a number,
/// not a quantity — and the panel's rendering rule agrees.
#[test]
fn a_count_parameter_has_no_written_unit() {
    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("panel-param-count", tol);
    let name = VarName::from_static("holes");
    let (doc, _) = common::edited(
        &doc,
        DocEdit::DeclareVar {
            name: name.clone(),
            def: pncad::document::VarDecl::Free(FreeVar::Count { value: 6 }),
        },
        tol,
    );
    let row = props::variable_rows(&doc)
        .into_iter()
        .find(|row| row.label.name() == Some(&name))
        .expect("the variable row");
    assert_eq!(row.unit, None);
    assert_eq!(
        rendering_unit(row.dimension, row.unit, Notation::DEFAULT),
        None
    );
    assert_eq!(row.value, SlotValue::Count(6));
}

/// **A variable's `range?` reading is written in the unit the variable
/// is declared in**, and this row establishes that by STARTING the run:
/// it asks, builds the witness, then reads the line the panel would
/// draw. Both variables below drive the same feature and differ only in
/// the notation they were DECLARED in.
#[test]
fn a_parameters_range_reads_in_the_unit_it_is_declared_in() {
    let reading = |value: FreeVar| {
        let tol = Tol::witness();
        let doc: Doc<ProfileProgram> = Doc::empty_derived("panel-param-range", tol);
        let name = VarName::from_static("thickness");
        let (doc, _) = common::edited(
            &doc,
            DocEdit::DeclareVar {
                name: name.clone(),
                def: pncad::document::VarDecl::Free(value),
            },
            tol,
        );
        let (doc, profile) = common::square_profile(&doc, 0.04, tol);
        let (doc, _) = common::inserted(
            &doc,
            Node::Extrude {
                profile: profile.into(),
                distance: Formula::named(name.clone(), Dimension::Length),
                slide: pncad::document::straight(),
            },
            tol,
        );
        let mut session = DocSession::inline(doc, tol);
        session.pump();
        let outcome = session.perform(SessionOp::ProveRange {
            target: RangeTarget::Variable {
                var: common::var_of(session.committed_doc(), name.as_str()),
            },
        });
        assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
        // One pump builds the witness: the line is the run's first.
        session.pump();
        let reading = session.range().expect("a run started").clone();
        let lines = reading.lines(session.doc());
        (reading.unit.map(|u| u.symbol()), lines.join("\n"))
    };

    // Declared in millimetres: the line says millimetres.
    let (unit, mm) = reading(FreeVar::written_length(WrittenLength::in_unit(8.0, MM)));
    assert_eq!(unit, Some("mm"), "the reading is in the declared unit");
    assert!(mm.contains(" mm"), "{mm}");
    assert!(!mm.contains(" m,") && !mm.contains(" m "), "{mm}");

    // The same variable declared canonically: same document, same
    // search, a different line — so the reading follows the
    // DECLARATION and not the dimension.
    let (unit, m) = reading(FreeVar::continuous(Dimension::Length, 0.008));
    assert_eq!(unit, Some("m"));
    assert!(m.contains(" m"), "{m}");
    assert!(!m.contains(" mm"), "{m}");
}

test_utils::loud_skip_marker!(
    feature = "app",
    row = app_lane_skipped_no_panel_display_coverage_here,
    absent = "coverage of the variable panel's writing",
);

/// **A variable field is shown, stepped and authored in the unit its
/// DECLARATION names** — `app::FieldWriting`, the value the panel
/// builds one field from.
///
/// Every assertion here can fail for the reason this unit was filed
/// about. A writing that ignored the declaration shows `0.05`; one that
/// inverted the conversion authors `60000`; one that picked its tick
/// before its unit steps a millimetre field by half a metre; one that
/// took the length constant for every dimension moves an angle field by
/// a thirtieth of a degree.
///
/// **What no value test in this crate reaches** is the widget itself:
/// the panel's `DragValue` lives inside a private `ViewerBehavior`
/// METHOD, which borrows the whole application and so cannot be
/// driven headlessly — where a free function over the `Ui` can be, and
/// several are (`viewer::pane::headless`, `pane::profile`,
/// `pane::viewport`, `widgets`). So "the field calls this" is held by
/// the two call sites being one line each rather than by a row here;
/// giving the field a seam of its own is what would change that.
#[cfg(feature = "app")]
#[test]
fn a_parameter_field_is_written_the_way_its_declaration_says() {
    use viewer::app::FieldWriting;

    let tol = Tol::witness();
    let doc: Doc<ProfileProgram> = Doc::empty_derived("panel-param-field", tol);
    let (doc, _) = common::edited(
        &doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("thickness"),
            def: pncad::document::VarDecl::Free(FreeVar::written_length(WrittenLength::in_unit(
                8.0, MM,
            ))),
        },
        tol,
    );
    let (doc, _) = common::edited(
        &doc,
        DocEdit::DeclareVar {
            name: VarName::from_static("in_metres"),
            def: pncad::document::VarDecl::Free(FreeVar::continuous(Dimension::Length, 0.008)),
        },
        tol,
    );
    let rows = props::variable_rows(&doc);
    let writing = |name: &'static str| {
        let row = rows
            .iter()
            .find(|row| row.label.name() == Some(&VarName::from_static(name)))
            .expect("the variable row");
        FieldWriting::of(row.dimension, row.unit, Notation::DEFAULT)
    };

    // The millimetre declaration: 8, stepped half a millimetre at a
    // time, authored back into metres.
    let mm = writing("thickness");
    assert_eq!(mm.unit.map(|u| u.symbol()), Some("mm"));
    assert_eq!(mm.shown(0.008), 8.0);
    assert_eq!(mm.authored(60.0), 0.06);
    assert_eq!(mm.tick, 0.5, "half a millimetre, in what the field says");

    // The same dimension declared canonically: the SAME half
    // millimetre, spelled in metres because that is what this field
    // says.
    let m = writing("in_metres");
    assert_eq!(m.unit.map(|u| u.symbol()), Some("m"));
    assert_eq!(m.shown(0.008), 0.008);
    assert_eq!(m.tick, 0.0005);
    assert_eq!(
        m.authored(m.tick),
        mm.authored(mm.tick),
        "one key over a length is one step, however the field is written"
    );

    // A slot field written the same way is written the SAME way — the
    // two rows reach `FieldWriting` from different documents' facts (a
    // literal's remembered unit, a declaration's) and must not come to
    // two answers.
    let (doc, profile) = common::square_profile(&doc, 0.04, tol);
    let (doc, extrude) = common::inserted(
        &doc,
        Node::Extrude {
            profile: profile.into(),
            distance: common::len_mm(0.008),
            slide: pncad::document::straight(),
        },
        tol,
    );
    let slot = props::slot_rows(&doc, extrude)
        .into_iter()
        .find(|row| row.slot == SlotId::Distance)
        .expect("the distance row");
    assert_eq!(
        FieldWriting::of(slot.dimension, slot.unit, Notation::DEFAULT),
        mm
    );

    // Each dimension keeps its own tick, and a count keeps whole
    // numbers: the mistakes `props::arrow_tick`'s per-dimension tick
    // and its count tick of one exist to answer. "Each" is
    // `Dimension::ALL`, so the claim is about the lattice rather than
    // about the dimensions a list written here happens to name.
    let canonical = |dimension| FieldWriting::of(dimension, None, Notation::CANONICAL).tick;
    let ticks: Vec<f64> = Dimension::ALL.iter().map(|dim| canonical(*dim)).collect();
    for (i, tick) in ticks.iter().enumerate() {
        assert!(
            !ticks[..i].contains(tick),
            "{:?} steps by {tick}, the tick an earlier dimension already took",
            Dimension::ALL[i]
        );
    }
    assert_eq!(canonical(Dimension::Count), 1.0);
}

/// **A field's own render, typed back, is not an edit**, and it is
/// every figure of the value: what an `egui::DragValue` commits when
/// focus leaves it is the text it showed, so a field whose text were a
/// rounding would move the value and charge an undo step for a click
/// nobody meant as one. Held over seventeen-figure values, one per
/// dimension that has a notation.
#[test]
fn a_fields_own_render_typed_back_is_not_an_edit() {
    let cases: [(Dimension, f64); 3] = [
        (Dimension::Length, 1.234_567_890_123_456_7),
        (Dimension::Angle, 2.345_678_901_234_567),
        (Dimension::Scalar, 12.345_678_901_234_567),
    ];
    for (dimension, canonical) in cases {
        let unit = rendering_unit(dimension, None, Notation::DEFAULT);
        let number = props::shown_value(unit, canonical).expect("the notation names it");
        let text = number.seed();
        let read: f64 = text
            .parse()
            .unwrap_or_else(|_| panic!("{canonical} renders as {text}, which is not a number"));
        assert_eq!(
            props::authored_in(unit, read).to_bits(),
            canonical.to_bits(),
            "{dimension}: {canonical} renders as {text}, which is another value"
        );
        assert!(
            props::echoed(&text, &text),
            "{dimension}: the chrome's own render, handed back, is not an edit"
        );
        // And a number the user actually moved still is.
        assert!(
            !props::echoed(&number.text(number.shown() * 2.0), &text),
            "{dimension}: a number nobody echoed is an edit"
        );
    }
}

/// **The guard has no band, and this row is what says so.**
///
/// The deltas shrink geometrically from one a person would plainly
/// type down to the last one an `f64` at this magnitude can hold, so a
/// guard shaped as a tolerance is red here at WHATEVER tolerance it is
/// set to: widening or narrowing a band only moves which of these rows
/// fails, never whether one does. That is what a fixture inside a
/// chosen band plus one far outside it cannot do — it goes green at
/// every tolerance but the one it was written against.
///
/// `1000` in millimetres is the case the residue is about: a metre
/// written in the notation a person works in, where 5·10⁻⁴ of the
/// value is half a millimetre.
#[test]
fn no_delta_from_the_render_is_small_enough_to_be_an_echo() {
    let showing = 1000.0_f64;
    let rendered = props::FieldNumber::bare(showing).text(showing);
    assert!(
        props::echoed(&rendered, &rendered),
        "the render itself is the echo"
    );
    let mut delta = 0.5_f64;
    let mut rows = 0_u32;
    // Down to the last delta this magnitude can still hold: below it
    // the sum IS the value and there is no other number to type.
    while showing + delta > showing {
        let typed = format!("{}", showing + delta);
        assert!(
            !props::echoed(&typed, &rendered),
            "a field showing {rendered} was typed {typed} and called it an echo"
        );
        delta /= 2.0;
        rows += 1;
    }
    assert!(
        rows > 40,
        "only {rows} deltas: the sweep must reach the bottom of the type, \
         or it is one fixture again"
    );
}

/// **Whitespace is not part of what a field says.** The parser trims
/// before reading, so the guard does too — a user who selects the
/// text and retypes it with a space has still typed the render.
#[test]
fn the_guard_trims_the_way_the_parser_does() {
    assert!(props::echoed("  40.0 ", "40.0"));
    assert!(!props::echoed("40", "40.0"));
}

/// **A field showing SOURCE is compared against its source.** A slot
/// driven by an expression, and a slot whose value did not evaluate,
/// show text rather than a number — the same guard answers for them,
/// so re-typing the source is not an edit and a number typed over it
/// is, which is what the driven refusal is owed: it is raised at the
/// door, and a guard that swallowed the write would leave the user
/// with no sentence at all.
#[test]
fn a_field_showing_source_echoes_its_source_and_nothing_else() {
    assert!(props::echoed("w * 2", "w * 2"));
    assert!(!props::echoed("40", "w * 2"));
    assert!(!props::echoed("w * 3", "w * 2"));
}

/// **The create form mints the notation it was authoring in**, through
/// the total doors — `props::doc_variable` over a picked unit is a
/// declaration whose `display_unit` is that unit and whose value is
/// the canonical one it was handed, unscaled.
#[test]
fn the_create_door_mints_a_declaration_in_the_unit_it_was_given() {
    let minted = props::doc_variable(
        Dimension::Length,
        SlotValue::Continuous(0.05),
        Some(MM.def()),
    );
    assert_eq!(
        minted,
        FreeVar::written_length(WrittenLength::canonical_in(0.05, pncad::prelude::MM))
    );
    let row = props::variable_rows(&common::declared(
        "mint-mm",
        &VarName::from_static("base_r"),
        minted,
        Tol::witness(),
    ))
    .pop()
    .expect("the declared variable");
    assert_eq!(row.unit.map(|u| u.symbol()), Some("mm"));
    assert_eq!(row.value, SlotValue::Continuous(0.05), "and not rescaled");
    assert_eq!(in_written(row.value.as_f64(), MM.def()), 50.0);

    // The angle door is its mirror, and a dimension with no notation
    // takes the canonical declaration — there is nothing to pick.
    let angle = props::doc_variable(
        Dimension::Angle,
        SlotValue::Continuous(1.0),
        Some(DEG.def()),
    );
    assert_eq!(
        props::variable_rows(&common::declared(
            "mint-deg",
            &VarName::from_static("sweep"),
            angle,
            Tol::witness()
        ))
        .pop()
        .and_then(|row| row.unit)
        .map(|u| u.symbol()),
        Some("deg")
    );
    assert_eq!(
        props::doc_variable(Dimension::Scalar, SlotValue::Continuous(2.0), None),
        FreeVar::continuous(Dimension::Scalar, 2.0)
    );
    assert_eq!(
        props::doc_variable(Dimension::Count, SlotValue::Count(6), None),
        FreeVar::Count { value: 6 }
    );
}

/// A pattern of `count` copies of a small block, spaced along x, and
/// the session holding it; `fused` asks for the fused output.
fn pattern(count: i64, fused: bool) -> (DocSession, RecipeNodeId) {
    let tol = Tol::witness();
    let mut session = common::inline_without_door(Doc::empty_derived("pattern-rows", tol), tol);
    let body = common::xy_box_in(&mut session, [0.02, 0.02, 0.01]);
    let rule = viewer::session::PatternRuleSpec::Linear {
        direction: viewer::PatternDirection::Axis(pncad::document::TargetAxis::X),
        spacing: common::len(0.07),
    };
    let input = body.into();
    let op = if fused {
        SessionOp::AddFusedPattern { input, count, rule }
    } else {
        SessionOp::AddPattern { input, count, rule }
    };
    let before = session.committed_doc().ids();
    let outcome = session.perform(op);
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let doc = session.committed_doc();
    let placement = doc
        .ids()
        .into_iter()
        .find(|id| !before.contains(id) && matches!(doc.node(*id), Some(Node::Place { .. })))
        .expect("the pattern placed its copies");
    let selected = session.perform(SessionOp::Select(Selection::Node(placement)));
    assert!(selected.refusal.is_none(), "{:?}", selected.refusal);
    (session, placement)
}

/// The selected node's one row that reads per member, after asserting
/// no row of it reads nothing.
fn per_member_row(session: &DocSession) -> SlotRow {
    let rows = session.slot_rows();
    let refused: Vec<_> = rows.iter().filter(|row| row.value.is_err()).collect();
    assert!(refused.is_empty(), "rows that read nothing: {refused:?}");
    let per_member: Vec<SlotRow> = rows
        .into_iter()
        .filter(|row| matches!(row.value, Ok(Reading::PerMember(_))))
        .collect();
    let [row] = per_member.as_slice() else {
        panic!("one row reads the index: {per_member:?}");
    };
    row.clone()
}

fn members(row: &SlotRow) -> &MemberValues {
    match &row.value {
        Ok(Reading::PerMember(members)) => members,
        other => panic!("a reading per member, not {other:?}"),
    }
}

/// `value` metres as the field and the note say it.
fn said(value: f64) -> String {
    props::computed_text(Dimension::Length, value, Notation::DEFAULT)
}

/// The placement's slide through the text door.
fn slide_to(session: &mut DocSession, placement: RecipeNodeId, row: &SlotRow, text: &str) {
    let outcome = session.perform(SessionOp::SetSlotExpression {
        node: placement,
        slot: row.slot,
        text: text.to_owned(),
    });
    assert!(outcome.refusal.is_none(), "{text}: {:?}", outcome.refusal);
}

/// **A slot that reads a pattern's member index shows its value at
/// each member**, not a refusal: outside a member the index has no
/// value, so the row says the one it has in each. The other rows of
/// the same placement read no index and keep their one value.
#[test]
fn a_patterns_member_indexed_rows_show_each_members_value() {
    for fused in [false, true] {
        let (session, _) = pattern(3, fused);
        let row = per_member_row(&session);
        let members = members(&row);
        let expected: Vec<_> = (0..3_i64)
            .map(|k| {
                #[allow(clippy::cast_precision_loss)]
                let slide = k as f64 * 0.07;
                (vec![k], Ok(SlotValue::Continuous(slide)))
            })
            .collect();
        assert_eq!(
            members.members(),
            expected,
            "fused {fused}: each member slides k spacings"
        );
        assert_eq!(
            props::field_text(&row, Notation::DEFAULT).expect("a driven row shows its reading"),
            format!("{} … {}", said(0.0), said(2.0 * 0.07)),
            "fused {fused}: the field shows the least member's value and the greatest's"
        );
        let k = &members.over()[0];
        assert_eq!(
            members.spelled(Dimension::Length, Notation::DEFAULT),
            format!(
                "{k} = 0: {}; {k} = 1: {}; {k} = 2: {}",
                said(0.0),
                said(0.07),
                said(2.0 * 0.07),
                k = viewer::nodes::spelled_var(k)
            ),
            "fused {fused}: the note names each member and its value"
        );
        assert!(
            members
                .refusals(&Doc::empty_derived("refusals", pncad::tolerance::witness()))
                .is_empty(),
            "fused {fused}: no member refused"
        );
    }
}

/// **A member that refuses is said wherever it falls**: the field shows
/// no span over it, and the note names it with its refusal even past
/// the members it spells.
#[test]
fn a_refused_member_past_the_spelled_ones_is_still_said() {
    let (mut session, placement) = pattern(10, false);
    let row = per_member_row(&session);
    slide_to(&mut session, placement, &row, "1 mm / (scalar(k) - 7)");
    let row = per_member_row(&session);
    let members = members(&row);
    let refused: Vec<i64> = members
        .members()
        .iter()
        .filter(|(_, value)| value.is_err())
        .map(|(at, _)| at[0])
        .collect();
    assert_eq!(refused, [7], "the member dividing by zero refuses");
    let field = props::field_text(&row, Notation::DEFAULT).expect("a driven row shows its reading");
    assert_eq!(
        field,
        format!("{} (1 of 10 members refused)", props::NO_VALUE),
        "the field shows no span over a refused member"
    );
    let k = &members.over()[0];
    let spelled = members.spelled(Dimension::Length, Notation::DEFAULT);
    assert!(
        spelled.ends_with("; and 4 more")
            && !spelled.contains(&format!("{k} = 7", k = viewer::nodes::spelled_var(k))),
        "the note spells six members, then counts the rest: {spelled}"
    );
    let refusals = members.refusals(&Doc::empty_derived("refusals", pncad::tolerance::witness()));
    assert!(
        matches!(refusals.as_slice(), [line] if line.starts_with(&format!("refused at {k} = 7: ", k = viewer::nodes::spelled_var(k)))),
        "one refusal, at member 7 alone, past the spelled six: {refusals:?}"
    );
}

/// **A refusal is said once, with every member it refused at**, and a
/// family refusing at each member says its refusal once, its members
/// named to a bound and counted past it.
#[test]
fn a_refusal_is_said_once_with_the_members_it_refused_at() {
    let (mut session, placement) = pattern(10, false);
    let row = per_member_row(&session);
    slide_to(
        &mut session,
        placement,
        &row,
        "1 mm / ((scalar(k) - 3) * (scalar(k) - 7))",
    );
    let row = per_member_row(&session);
    let alike = members(&row);
    let k = &alike.over()[0];
    let refusals = alike.refusals(&Doc::empty_derived("refusals", pncad::tolerance::witness()));
    assert!(
        matches!(refusals.as_slice(), [line] if line.starts_with(&format!("refused at {k} = 3, 7: ", k = viewer::nodes::spelled_var(k)))),
        "members 3 and 7 refuse alike, said once: {refusals:?}"
    );

    let (mut session, placement) = pattern(20, false);
    let row = per_member_row(&session);
    slide_to(&mut session, placement, &row, "1 mm / (scalar(k) * 0)");
    let row = per_member_row(&session);
    let every = members(&row);
    let k = &every.over()[0];
    let refusals = every.refusals(&Doc::empty_derived("refusals", pncad::tolerance::witness()));
    assert!(
        matches!(
            refusals.as_slice(),
            [line] if line.starts_with(&format!("refused at {k} = 0, 1, 2, 3, 4, 5, and 14 more: ", k = viewer::nodes::spelled_var(k)))
        ),
        "every member refuses alike: six named, the rest counted: {refusals:?}"
    );
}

/// **The span is the least and the greatest value**, not the first
/// member's and the last's: a slot that falls and rises again reads
/// over its whole range.
#[test]
fn a_non_monotone_slots_span_is_its_least_and_greatest() {
    let (mut session, placement) = pattern(3, false);
    let row = per_member_row(&session);
    slide_to(
        &mut session,
        placement,
        &row,
        "(scalar(k) - 1) * (scalar(k) - 1) * 1 mm",
    );
    let row = per_member_row(&session);
    let values: Vec<f64> = members(&row)
        .members()
        .iter()
        .map(|(_, value)| value.as_ref().expect("evaluates").as_f64())
        .collect();
    assert_eq!(values, [0.001, 0.0, 0.001], "the slide falls and rises");
    assert_eq!(
        props::field_text(&row, Notation::DEFAULT).expect("a driven row shows its reading"),
        format!("{} … {}", said(0.0), said(0.001)),
    );
}

/// A plate whose extrude distance reads an index of `count` members.
fn plate_reading_an_index(count: i64) -> (DocSession, RecipeNodeId) {
    let tol = Tol::witness();
    let (doc, _profile, extrude) = common::parametric_plate(tol);
    let doc = pncad::document::apply(
        &doc,
        &DocEdit::DeclareVar {
            name: VarName::new("k").expect("a name"),
            def: pncad::document::VarDecl::Index {
                count: Formula::count(count),
                after: None,
            },
        },
        tol,
    )
    .expect("an index declares")
    .doc;
    // The plate is the product, which a body reading `k` cannot be
    // unless a binder yields it (D10 `[repetition]`); the row is the
    // panel's, so the product is cleared first.
    let doc = pncad::document::apply(&doc, &DocEdit::SetProduct { product: None }, tol)
        .expect("the product clears")
        .doc;
    let mut session = DocSession::inline(doc, tol);
    let outcome = session.perform(SessionOp::SetSlotExpression {
        node: extrude,
        slot: SlotId::Distance,
        text: "scalar(k) * 1 mm + 1 mm".to_owned(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let selected = session.perform(SessionOp::Select(Selection::Node(extrude)));
    assert!(selected.refusal.is_none(), "{:?}", selected.refusal);
    (session, extrude)
}

/// **Any slot reading an index reads per member**, not a placement's
/// alone — and an index of no members says so rather than spanning
/// nothing.
#[test]
fn an_extrude_reading_an_index_reads_per_member_and_none_at_zero() {
    let (session, _) = plate_reading_an_index(3);
    let row = per_member_row(&session);
    assert_eq!(row.slot, SlotId::Distance);
    let values: Vec<f64> = members(&row)
        .members()
        .iter()
        .map(|(_, value)| value.as_ref().expect("evaluates").as_f64())
        .collect();
    assert_eq!(values, [0.001, 0.002, 0.003], "one distance per member");

    let (session, _) = plate_reading_an_index(0);
    let row = per_member_row(&session);
    let members = members(&row);
    assert!(members.members().is_empty(), "an index of no members");
    let k = &members.over()[0];
    assert_eq!(
        props::field_text(&row, Notation::DEFAULT).expect("a driven row shows its reading"),
        format!("{k} has no members", k = viewer::nodes::spelled_var(k))
    );
    assert_eq!(
        members.spelled(Dimension::Length, Notation::DEFAULT),
        format!("{k} has no members", k = viewer::nodes::spelled_var(k))
    );
}

/// **A named defined variable reading an index reads per member**, as
/// a slot does, rather than refusing into a zero under its formula.
#[test]
fn a_defined_variable_reading_an_index_reads_per_member() {
    let (mut session, _) = plate_reading_an_index(2);
    let outcome = session.perform(SessionOp::DeclareVar {
        name: VarName::new("step").expect("a name"),
        value: FreeVar::continuous(Dimension::Length, 0.001),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let step = props::variable_rows(session.committed_doc())
        .into_iter()
        .find(|row| viewer::nodes::spelled_var(&row.label) == "step")
        .expect("declared")
        .var;
    let outcome = session.perform(SessionOp::SetVariableText {
        var: step,
        text: "scalar(k) * 2 mm".to_owned(),
    });
    assert!(outcome.refusal.is_none(), "{:?}", outcome.refusal);
    let row = props::defined_rows(session.committed_doc())
        .into_iter()
        .find(|row| row.var == step)
        .expect("step is defined now");
    let Ok(Reading::PerMember(members)) = &row.value else {
        panic!("a reading per member, not {:?}", row.value);
    };
    let values: Vec<_> = members.members().iter().map(|(_, v)| v.clone()).collect();
    assert_eq!(
        values,
        [
            Ok(SlotValue::Continuous(0.0)),
            Ok(SlotValue::Continuous(0.002))
        ]
    );
}

/// **No count names a unit, so every count field steps by one.**
/// `FieldWriting::of` no longer special-cases a `Count`: its tick is
/// the count tick through `shown_in(unit, ..)`, which is one only while
/// `unit` is `None`. That holds because nothing a count row reads a
/// unit from can carry one — the literal door (which the loader and
/// the Python bindings both reach) refuses a count in every table row,
/// a count's lone number remembers none, and a lone ratio is a scalar.
/// Red if any of those doors comes to let a count name a unit.
#[cfg(feature = "app")]
#[test]
fn no_count_names_a_unit_so_every_count_field_steps_by_one() {
    use pncad::document::{Dimension, Formula};
    use viewer::app::FieldWriting;
    for row in pncad::quantity::UNITS {
        assert!(
            Formula::literal_with_unit(1.0, Dimension::Count, row).is_err(),
            "a count is refused written in {:?}",
            row.symbol()
        );
        assert_eq!(
            FieldWriting::of(Dimension::Count, None, Notation::DEFAULT.with(row)).tick,
            1.0,
            "a count steps by one in every notation"
        );
    }
    let count = Formula::count(3);
    assert_eq!(count.dim(), Dimension::Count);
    assert_eq!(count.display_unit(), None, "a lone count names no unit");
}
