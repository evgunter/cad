---
id: at-1e-6-twenty-turns-leave-a-face-whose-area-the-band-does-not-decide
kind: issue
title: At 1e-6 a thread of twenty turns leaves a face whose area the band does not decide, so all four twenty-turns quarters are red since PR 11577
status: closed
closed: 2027-01-02
opened: 2026-12-28
priority: P2
cost: E
---


The four rows `sweep::all screw_walls_turned_and_bored::twenty_turns_are_turned_at_any_angle_of_the_{first,second,third,last}_quarter`
(`crates/sweep/tests/screw_walls_turned_and_bored.rs`) fail at ε 1e-6, each on
the one angle where every body is made, in `holds_walls`'s mass properties:

```
5 of 24: bored: a face's share of the volume and surface area cannot be computed: whether the face's area is positive is undecided: enclosure [3.287360131985569e-6, 3.2874802955663797e-6] cannot be classified against the ambiguity band (1e-6, 9.999999999999999e-6)
```

The others read 8, 15 and 22 of 24, turned or bored, with areas from 1.5e-6
to 9.1e-6. An M6 thread's small faces have areas of a few square millimetres,
and at 1e-6 the band for an area runs from 1e-6 to 1e-5 square metres, so the
area is not decided positive and the measure refuses. The rows already let an
operation refuse where the tolerance is `loose` (at least 1e-7), but this
refusal comes from the measure, past the operation, and is not let.

**Red since NEWVERBS PR 11577 added the rows** (`newverbs/screw-coaxial`, merge
`fff221fe307`, 2026-12-27): the second quarter fails so there ("8 of 24:
turned"), and the four fail on main `97d835719df` (2026-12-28). The nightly of
2026-12-28 (run 52231440220) was the first to run them. At the default ε and
the least ε they pass.

The four were pinned red at 1e-6 on that refusal (GREEN, lane C, round 14).

**Green since NEWVERBS PR 12428, and the pins are off.** A thread's crest and
root are cylinders there, and the narrow face that the band did not decide was
a fit's share of one.

## Done when

At 1e-6 each quarter's bodies are measured, or the rows let the measure refuse
where the tolerance is loose, with the sentence that says why, and the
wrapper comes off.
