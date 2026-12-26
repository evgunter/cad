---
id: a-slider-built-where-a-leg-is-a-circle-cannot-check-its-whole-range
kind: issue
title: A body built where a slider makes an ellipse a circle cannot have the slider's whole range checked
status: open
opened: 2026-12-24
priority: P2
---

A sketch stores a leg as an arc of a circle where the ellipse is one to
within ε (PR 10422). A check of a slider's whole range follows the form
that was stored at the value where the body was built. If the slider stands
exactly where the ellipse is round, that form is a circle, and it does not
cover the rest of the range, so the check refuses. Built at any other value,
the range is checked as an ellipse.

`a_replay_keeps_the_recorded_form` (`crates/profile/tests/round_leg.rs`)
shows both at the profile: a recorded circle refuses at the segment's shape
over a range that holds an ellipse, and a recorded ellipse holds over a range
that holds a circle. Not run through the editor's own range check.
The same holds for a wall whose kind is a choice of form, a sphere or a
round cylinder (DESIGN `[surfaces]`, PR 10337).
