---
id: three-cone-fuzz-tests-pass-when-the-cone-reads-nothing
kind: issue
title: Three cone fuzz tests would stay green if the cone reads no probe at all: unread is counted and printed, never bounded
status: open
opened: 2026-12-25
priority: P3
cost: E
---

Found by inspection of `crates/topo/src/boolean/cone_fuzz.rs`, 2026-12-25.
Nothing was run.

## What

Three fuzz tests judge only the readings the cone decides, and count the
rest without bounding them. If `Cone::reads_tied` (`link.rs:2504`) began to
refuse most or all probes, with any refusal but a contradiction, the cone
half of each would check little or nothing and still pass:

- `a_line_cone_never_contradicts_the_exact_oracle` (`cone_fuzz.rs:2988`):
  an `Err` adds to `counts.unread` and `causes`, then `continue`s (`:3079`).
- `a_given_side_never_contradicts_the_exact_oracle` (`:3166`): an `Err`
  that is not `contradicted()` adds to `unread` and `continue`s (`:3306`).
- `a_curved_bound_tied_with_a_sheet_reads_its_bend_against_the_exact_oracle`
  (`:3384`): the same at `:3550`, and `flat_unread` at `:3659` for its
  one-plane cones. Its bound-side half is guarded: at one point a bend that
  reads no side is an error.

The counts reach only `println!`, which a passing run does not show.

The sibling `the_consumers_paths_never_contradict_the_exact_oracle`
(`:2601`) already has the guard, and its doc says why: "Each family decides
at least a third of its probes, so a reader that reads nothing is red too"
(`Family::decided`, asserted at `:2697`).

Known-answer rows elsewhere (`link.rs`, `boolean/recl.rs`) do assert
decided readings, so a reader that refused everything would probably turn
those red. What is unguarded is a partial loss: a family drawn here and
nowhere else (held planes, bisector-parted faces, corners off the point,
sides given) going quietly unread.

## Done when

Each of the three asserts, per ε, a floor on the share of probes decided,
by family where a family is counted. Take the floors from the printed
counts of a real run, with room for the seed and for `fuzz::scaled`'s
smallest draw. Those shares were not measured for this row.
`test_utils::vacuity::Exposure` is the shared floor.
`work/vigil/topo-batteries-count-what-they-read-and-floor-none.md` is the
same finding on other topo batteries, and names none of these three.

## Read 2026-12-26 (nothing run)

Still unguarded in all three (`cone_fuzz.rs`). Two points for the floors:
- In `a_given_side_never_contradicts_the_exact_oracle` a probe can be read
  and still not judged: a side given about the apex that is not `p`'s goes
  through the mirrored point, and `continue`s before `defect` where another
  sector is within the band and slack. So `read - unread` overstates what is
  checked there; a floor on judged probes needs a count the test does not
  keep (`apex_judged` counts only the apex arm).
- `a_line_cone_never_contradicts_the_exact_oracle` keeps `family[0..6]` as
  counts of draws, and `counts` over all families together. A floor by
  family needs the reads split first, as `Family` does in
  `the_consumers_paths_never_contradict_the_exact_oracle`.
