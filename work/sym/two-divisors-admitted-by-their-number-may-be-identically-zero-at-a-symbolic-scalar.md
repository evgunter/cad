---
id: two-divisors-admitted-by-their-number-may-be-identically-zero-at-a-symbolic-scalar
kind: issue
title: Two lengths divided by once structure_positive passes them may be identically zero at a symbolic scalar
status: open
opened: 2026-12-24
priority: P3
cost: M
---

`SpanLocate::structure_positive` reads a value's number. At `Sym<f64>` a
value that is identically zero can round to a positive one (`sin π` is
`1.2e-16`), so a reader that asks it and then divides holds a quotient
whose number is ordinary and whose form is `0/0`. The verdict stands and
nothing can prove what it rests on.

That happened once: the parting meter's lever divided by such a sine, and a
half turn's two caps, kept as one plane, stopped proving their joint zero
(`sweep::all`
`a_form_names_the_zero_it_was_chosen_on::a_half_turns_kept_plane_rests_on_its_angle`).
It is cured there (`crates/geom-brep/src/face_parting.rs`, `at_run`): a
Zero is stated on a reading that divides by nothing.

Two other callers divide by what they asked about, read off the code by
BOXFINISH on PR 10099:

- `crates/sweep/src/skin.rs`, `chord_length_parameters`: a loft row's
  summed chords, then `acc / total`. Its comment says that a row that moves
  only by rounding counts as moving.
- `crates/geom-brep/src/mapped.rs`, `SketchLine::through`: the unit of a
  chord whose ends may be equal by algebra and apart by rounding.

**Neither is shown to be reached with an identically zero value**, and the
callers of helpers built on `structure_positive` (`pcurve_cache::rate`'s
`positive` is one) were not gone through.

Wanted: a body or a sketch that reaches either with such a value, or the
reason none does, written beside the division.
