---
id: two-thin-plate-rows-give-no-answer-in-two-hours-at-the-least-eps
kind: issue
title: Two rows over a thin plate off a lofted wall give no answer in 1 h 56 min at ε 1.37e-12, past the nightly suite's half hour
status: open
opened: 2026-12-29
priority: P2
cost: M
---

Found by PR 12173's check of the suite at three ε. Main has it without that
PR.

## What

In `crates/sweep/tests/a_thin_plate_off_a_lofted_wall_settles_its_questions.rs`:

- `a_thin_plate_wound_against_its_senses_is_refused`
- `a_thin_plate_inside_out_is_refused_by_its_volume`

Each gave no answer in 7000 s at ε 1.37e-12 (`.config/least-eps`), where it was
stopped. That is main at 2929bc5b02, a debug build at opt-level 1, the two side
by side and beside other builds. The nightly suite ends a test at half an hour,
so both are expected red in its `least` leg until this is cured.

Both ask of `thin_plate`, a plate `100·ε` thick, so 1.37e-10 at this ε. Which
step spends the time was not read: building the plate (a lofted cylinder and a slab),
or the at-rest checks and the volume's walk. The file's third row asks plates
1e-3 and 1e-4 thick, and was not timed here.

## Done when

Both answer inside the nightly's limit at the least ε, with what they assert
unchanged, or the plate refuses early with a named reason and the rows say so.

## Since when: SECT's PR 11224 (2026-12-31, GREEN lane A)

Both turned slow at SECT's PR 11224 (`sect/fitted-spans`, merge `2db5e2c2fe7`), so the row
moved here from QUAD. Debug build at opt-level 1, ε 1.37e-12, each run alone:

- `a_thin_plate_wound_against_its_senses_is_refused`: bisected over main's first-parent
  merges between the 12-28 and 12-29 nightlies. It passes in 58 s at the merge before
  (`0395ab8a0e8`), and gives no answer in 600 s at PR 11224 and at the two later merges
  tried.
- `a_thin_plate_inside_out_is_refused_by_its_volume`: passes in 177 s at `0395ab8a0e8`, and
  gives no answer within 900 s at PR 11224 (that time includes the build).

GREEN lane C read both at about 100 s on four earlier mains in a release build. Which
step PR 11224 slows was not read.

