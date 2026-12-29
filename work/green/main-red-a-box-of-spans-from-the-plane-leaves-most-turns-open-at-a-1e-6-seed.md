---
id: main-red-a-box-of-spans-from-the-plane-leaves-most-turns-open-at-a-1e-6-seed
kind: issue
title: Main red at 1e-6 at one seed: a box of spans that start on the plane answers too few of its turns
status: open
opened: 2026-12-26
priority: P3
cost: E
---

## The finding

`geom-brep`
`curve_face::composite::member_rows::a_box_of_spans_that_start_on_the_plane_answers_as_every_member`
(`crates/geom-brep/src/curve_face/composite/member_rows.rs:287`, slow set)
draws its poses from a varying seed. At one seed at ε 1e-6 it is red on main
`bbff9690f16` and on `oneround/conic-root-slacks` alike: 17 turns answered and
34 left open, over the bound that `Found::hold` allows. None is answered
wrongly. Seeds 1 to 16 pass on both.

By reading, the bound counts a share of a varying draw of nine cases, so a
draw of hard cases passes it with nothing wrong. Not checked: whether the 34
should have been answered.

## Reproduce

    CAD_TOLERANCE_EPS=1e-6 CAD_FUZZ_EFFORT=1 CAD_FUZZ_SEED=0x880b4c18620cd2b0 \
      cargo test -p geom-brep --lib a_box_of_spans_that_start_on_the_plane
