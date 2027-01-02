---
id: a-long-flat-outlines-corner-stands-past-the-headroom-at-the-least-eps
kind: issue
title: At the least tolerance, a corner of a long, nearly level outline stands past the headroom from its written numbers, and nothing says so
status: open
opened: 2027-01-02
priority: P3
cost: H
---


**A silent error.** At ε = 1.37e-12 a drawn outline can build with a corner
farther from the place its written numbers give than the headroom
`(K − 1)·ε`, 1.2e-11 m. No step refuses, and nothing warns.

Found by the survey in `analysis/lever-drawn-corners/README.md`: nearly level
outlines, folded back every 300 m by turns, with their heights written at every
leg, or only at the start and the close. Of the falls and runs drawn, these pass
the headroom:

| Run | Falls |
|---|---|
| 1 km | 1:5000 and flatter |
| 2 km | 1:2000 and flatter |
| 10 km | every fall drawn, from 1:200 |

The worst is 4.8e-9 m, about 3500ε, at 10 km and 1:50000. Nothing at 0.1 km
passes it. At 1e-9 the same corner is at about half the headroom, and at 1e-6 it
is far inside, so there the effect is measured and small. That is why this row
is P3 and not the P1 that a gap on a design page has by default
(`crates/geom-core/README.md`, "Float rounding", *Not yet*).

The cause is the heading's own rounding, turned in place at every `.turn`, which
a leg until a height divides by its slope.

**Declined (the orchestrator, 2027-01-02)**, and easy to reopen:

- **Refusing where the replay at `Interval` encloses the end wider than the
  headroom.** It would refuse nothing measured at 1e-6 and 1e-9. At the least ε
  the last place of a 1 km coordinate is already about a twelfth of ε.
- **Double-double arithmetic for outlines**, which refuses nothing and would
  cure it. Not built, and its cost was not measured.

**What closes it**: such a corner is placed within the headroom, or the step
says that it is not.
