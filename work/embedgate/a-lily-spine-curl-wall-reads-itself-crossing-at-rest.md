---
id: a-lily-spine-curl-wall-reads-itself-crossing-at-rest
kind: issue
title: A lily blade whose spine curls past a full turn revisits its own body, and the at-rest gate refuses it; the probe that pinned it building moves to the refusal
status: closed
opened: 2026-12-20
priority: P1
cost: E
pr: 9682
closed: 2026-12-20
---

## Finding

`demo-tour::all lily::review_probes::the_spine_curl_wall_re_measured`
(`demos/tour/tests/lily.rs:1453`, its assert at `:1472`) is red in PR 9561's CI on head `a666bdfbe3` (run 50244822523),
`demos (tour + wild)` job 154966698050. The blade at curl 9 rad over 17
stations is refused: `LoftError::SelfIntersecting`, two `LoftedMeeting`s on
`Wall { loop_index: 0, segment: 1, sub_arc: 0, slab: 0 }`, sections
`0..=16`, at stations `(0.570, 0.294)` and `(0.0153, 0.990)`. The witness
points are "at most 1.27e-14 m apart", and the finding is
`BoundaryMeetsItself { faces: [4v1, 4v1] }`: one face against itself.

It is gate-carried. It fails the same way locally on gate `10dca666b7`
with only the demos root's `max_decisions` fix applied (that fix landed
on PR 9561). No gate PR ran the demos' tests before 9561, because the
tour did not compile against the gate since PR 9539.

It is P1: a valid demo body refused at the default ε. The row asserts that
every curl in `[0.45, …, 13.0]` lofts.

## Fix

Read whether the wall truly meets itself at 9 rad (a spine curl that
folds the blade). If it does, the pin moves to the refusal. If not, trace
why the at-rest gate's question finds two points of one face 1e-14 m apart
off every shared cell.

## Diagnosed (2026-12-20)

- **The refusal is correct.** The reading is the at-rest gate's
  injectivity question (the walk, with its verifier's witness). `T::leaf`
  at the loft door returns `BoundaryMeetsItself`, and
  `crates/sweep/src/loft.rs:249-262` relays it as
  `LoftError::SelfIntersecting`. Tiers 1-3 are silent on this body.
- **It is real, not an ε artefact.** `try_lofted_blade`'s spine is a
  circular arc of one radius, `len / curl` (`demos/tour/src/lily.rs`
  `blade_station`), so past `2π` it returns through its own body.
  - The two meetings on wall face `4v1` sit at `v` 0.294 and 0.990. At
    curl 9 that is spine angles 2.65 and 8.91 rad, 6.26 rad apart: one
    turn, less the roll and the section's width.
  - The 1.3e-14 m is two coincident points of the wall a turn apart, and
    the blade's material overlaps itself there.
- **Whose.** The gate's at-rest gate at the loft's finish. Main, which
  asks no embedding question at the loft door, passes the probe (main
  `8c379f2334`, run locally in its own target directory, 42 s).
  `lofted_blade`'s own doc already said "the kernel has no gate that says
  so".

## The fix (PR 9682)

Tests and prose only.
- **The lily probe.**
  `demos/tour/tests/lily.rs`'s `the_spine_curl_wall_re_measured` now
  builds the blade to 6.0 rad at 17 stations. At 9.0 and 13.0 it asserts
  `SelfIntersecting`, both meetings on the blade's wall, a whole number of
  the spine's turns apart along it.
- **No crossing kind to assert.** `BoundaryMeetsItself` carries faces,
  stations and a witness, so the turn between the meetings is what is
  pinned.
- **The doc.** `lofted_blade`'s doc names the third wall.
- **The three sweep twins** move the same way, each red on the gate for
  this revisit, through `crates/sweep/tests/common`'s
  `refused_a_turn_apart`:
  - `bool6_per_slab_stacking::a_curl_past_a_full_turn_refuses_where_the_spine_revisits_itself`;
  - `bool6_r2_probes::r2_a_spine_past_a_full_turn_refuses_its_self_overlap`;
  - `bool6r1_probes::the_straddle_set_builds_to_a_full_turn_and_the_sampling_wall_refuses`.

