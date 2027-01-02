//! **The slot alphabet read INWARD** — a slot's stable word back to
//! the [`SlotId`] it names.
//!
//! [`crate::tags::slot_id_tag`] writes the word a refusal publishes;
//! this reads the same word off a caller. The two are ONE alphabet and
//! must stay one: a refusal that answers `slot` and a door that takes
//! one are the same address written in the two directions, so a
//! spelling accepted here that no refusal answers in — or a word a
//! refusal answers with that is not accepted here — breaks the
//! round trip a caller retries on.
//!
//! # Why it is not in `tags.rs`
//!
//! That module holds the tag FUNCTIONS — `(..) -> &'static str` and
//! nothing else — and is read as a TABLE by the tests' tag-table
//! reader. A function answering a `SlotId` is not one of those, and a
//! reader enumerating tag values would stop at it rather than
//! enumerate it. Sited here, the reader reads the forward map whole
//! and this file is checked against the words it reads there.
//!
//! # The words with no reading
//!
//! `program` names one expression inside a profile PROGRAM, and its
//! address is completed by two integers and an argument role that the
//! word does not carry; `station_slide` and `station_spin` name one move
//! of a loft section's station, completed by the section and the
//! move's place in the station; `strut_fraction` names one end of a strut
//! of a loft's match, completed by the strut and the section; and `value_slide` and `value_spin` a
//! value's number, completed by the constraint; `side` names one side of a constraint,
//! completed by the constraint and the side; a loft's `section`, a
//! union's or a `⊔`'s `member`, a subtract's `cut`, a measure's `measured` and a clearance
//! assertion's `cleared` name one entry of a list, completed by its
//! position; `point` names one point argument of a profile's step,
//! completed as `program` is; `index` names
//! one index of an indexed read, completed by the seat it reads at and
//! the index's position. There is nothing to answer with, so each
//! answers nothing —
//! the same stop the forward map makes one level out, where the word
//! says which kind of slot it is and the rest of the address is in the
//! refusal's prose.

use pncad::document::{BoundEnd, LineMove, OperandSlot, SketchAxis, SlotId};

/// The [`SlotId`] a stable slot word names, or `None` for a word
/// outside the alphabet.
///
/// Exhaustive over [`crate::tags::slot_id_tag`]'s values by test: a
/// slot the kernel adds gains a word there, and a word with no arm
/// here is a slot a caller can read off a refusal and cannot write
/// back at.
pub fn slot_from_word(word: &str) -> Option<SlotId> {
    let slot = match word {
        "axis_slide_x" => SlotId::AxisLine(LineMove::SlideX),
        "axis_slide_y" => SlotId::AxisLine(LineMove::SlideY),
        "axis_spin" => SlotId::AxisLine(LineMove::Spin),
        "distance" => SlotId::Distance,
        "slide_x" => SlotId::Slide(SketchAxis::X),
        "slide_y" => SlotId::Slide(SketchAxis::Y),
        "radius" => SlotId::Radius,
        "chamfer_distance" => SlotId::ChamferDistance,
        "shell_thickness" => SlotId::ShellThickness,
        "draft_angle" => SlotId::DraftAngle,
        "least_draft" => SlotId::LeastDraft,
        "revolve_angle" => SlotId::RevolveAngle,
        "tube_major_radius" => SlotId::TubeMajorRadius,
        "tube_minor_radius" => SlotId::TubeMinorRadius,
        "tube_window_start" => SlotId::TubeWindowStart,
        "tube_window_end" => SlotId::TubeWindowEnd,
        "tube_wall" => SlotId::TubeWall,
        "v_degree" => SlotId::VDegree,
        "heading" => SlotId::Heading,
        "climb" => SlotId::Climb,
        "turns" => SlotId::Turns,
        "length" => SlotId::ScrewLength,
        "across_x" => SlotId::AcrossX,
        "across_y" => SlotId::AcrossY,
        "clearance_low" => SlotId::ClearanceBound(BoundEnd::Low),
        "clearance_high" => SlotId::ClearanceBound(BoundEnd::High),
        "bound" => SlotId::Bound,
        // The operands, by their field's word (D10: an operand is a
        // slot written through the same door).
        "profile" => SlotId::Operand(OperandSlot::Profile),
        "path" => SlotId::Operand(OperandSlot::Path),
        "outline" => SlotId::Operand(OperandSlot::Outline),
        "axis" => SlotId::Operand(OperandSlot::Axis),
        "axis_line" => SlotId::Operand(OperandSlot::AxisLine),
        "frame" => SlotId::Operand(OperandSlot::Frame),
        "target" => SlotId::Operand(OperandSlot::Target),
        "source" => SlotId::Operand(OperandSlot::Source),
        "tool" => SlotId::Operand(OperandSlot::Tool),
        "from" => SlotId::Operand(OperandSlot::From),
        "cuts" => SlotId::Operand(OperandSlot::Cuts),
        "members" => SlotId::Operand(OperandSlot::Members),
        "input" => SlotId::Operand(OperandSlot::Input),
        "of" => SlotId::Operand(OperandSlot::Of),
        "selection" => SlotId::Operand(OperandSlot::Selection),
        "open" => SlotId::Operand(OperandSlot::Open),
        "walls" => SlotId::Operand(OperandSlot::Walls),
        "neutral" => SlotId::Operand(OperandSlot::Neutral),
        "pull" => SlotId::Operand(OperandSlot::Pull),
        "face" => SlotId::Operand(OperandSlot::Face),
        "body" => SlotId::Operand(OperandSlot::Body),
        "released" => SlotId::Operand(OperandSlot::Released),
        "leaning" => SlotId::Operand(OperandSlot::Leaning),
        "plane" => SlotId::Operand(OperandSlot::Plane),
        "target_space" => SlotId::Operand(OperandSlot::Space),
        _ => return None,
    };
    Some(slot)
}
