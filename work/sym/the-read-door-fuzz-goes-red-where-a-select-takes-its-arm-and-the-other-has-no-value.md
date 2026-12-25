---
id: the-read-door-fuzz-goes-red-where-a-select-takes-its-arm-and-the-other-has-no-value
kind: issue
title: The read door's fuzz goes red on a seed: over a box a select is read by the arm its zero decision takes, where the other arm has no value at some members
status: open
opened: 2026-12-25
priority: P2
cost: M
---


`sym::read::review_probe::random_programs_hold_every_member` (`geom-core`, the fast set) draws a new seed each
run. On main `74c0ca92ab` it fails with `CAD_FUZZ_SEED=0x2898f2d96ebef48c`: `member_undefined_under_read` is 8, and
the row asks for 0 (`crates/geom-core/src/sym/read_review_probe_rows.rs:445`).

The first five it prints are of one program, over `p0` in [-149.85, 150.15] and `p1` in [-499.5, 500.5]:

    select(0, p0 + 3·p1, √(p0 + p1)),   its decision written as (p0 + 2·p1) − (p0 + 2·p1)

The decision is the zero form, so the read takes the first arm, which has a value everywhere, and answers over the
whole box. At a member with `p0 + p1 < 0` the probe evaluates the program at a point, both arms with it, and
gets an uncertified value from the arm that is not taken. So the door gives an enclosure where the evaluation says
that there is none. The probe also prints `INVALID DECIDED WITH UNDEFINED MEMBER` for the same members.

**Not decided here**: whether the read is wrong, or the probe. The taken arm's value is right by the reals. What a
`select` is where the arm it leaves has no value is not stated in what was read.

Found while a unit's rows were run (its rules play no part: the program has no function they touch).
