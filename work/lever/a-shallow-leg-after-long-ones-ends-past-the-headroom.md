---
id: a-shallow-leg-after-long-ones-ends-past-the-headroom
kind: issue
title: A nearly level leg until a height, drawn after long legs, can end past the headroom from its written numbers, and nothing says so
status: open
opened: 2027-01-02
priority: P1
cost: H
---

**A silent error.** A drawn outline can build with a corner farther from the
place that its written numbers give than the headroom `(K − 1)·ε`. No step
refuses, and nothing warns. Main does it too, at about the same sizes or larger ones.

The pen adds no more than the last place of a stored corner
(`crates/profile/src/path/pose.rs`). What it is given is already rounded: a
leg's displacement at the leg's own length, and a heading at each turn. A leg
until a height divides what the height has lost by its slope. Worst end, in
units of 1e-9 m, 400 drawings a cell (`analysis/lever-drawn-corners/README.md`):

| Before the shallow leg | 1:100 | 1:1000 | 1:5000 | 1:10000 | 1:50000 | 1:100000 | 1:500000 |
|---|---|---|---|---|---|---|---|
| one leg of 10 m | < 0.001 | 0.0014 | 0.0064 | 0.013 | 0.069 | 0.13 | 0.65 |
| one leg of 100 m | 0.0011 | 0.011 | 0.057 | 0.11 | 0.56 | 1.2 | 6 |
| one leg of 300 m | 0.004 | 0.039 | 0.21 | 0.45 | 1.9 | 4.3 | 19 |
| one leg of 1000 m | 0.01 | 0.099 | 0.49 | 1 | 5.1 | 10 | 50 |
| six turned legs of 10 m | < 0.001 | 0.0076 | 0.04 | 0.091 | 0.4 | 0.7 | 4.9 |
| six turned legs of 100 m | 0.0073 | 0.076 | 0.36 | 0.57 | 3.3 | 7.3 | 37 |
| six turned legs of 300 m | 0.024 | 0.23 | 1.2 | 1.8 | 12 | 23 | 1.2e+02 |
| six turned legs of 1000 m | 0.082 | 0.74 | 3.4 | 8.6 | 42 | 69 | 3.4e+02 |

The headroom is 9000 in these units at ε = 1e-6, 9 at 1e-9 and 0.012 at
1.37e-12. So what passes it is:

- at 1e-6, nothing drawn;
- at 1e-9, 1:100000 and flatter after one leg of 1 km, and 1:50000 and flatter
  after six turned legs of 300 m. After six of 1 km, 1:10000 is just inside;
- at 1.37e-12, every fall after six turned legs of 300 m, 1:1000 and flatter
  after one of 300 m, and 1:10000 and flatter after one of 10 m.

Nearly level outlines folded back by turns, which that survey also draws, stay
inside at 1e-9 out to 10 km and 1:50000. At 1.37e-12 they pass it from 1 km at
1:10000, 2 km at 1:2000 and 10 km at every fall drawn.

**The order of work (the orchestrator, 2027-01-02).** An earlier decision not to
refuse here is withdrawn: it rested on nothing passing at ε = 1e-9.

1. **The cure**: legs and headings held more exactly in the pen alone, with its
   cost measured.
2. **If that is too dear or does not reach, a typed refusal**, from a bound on
   what the legs and the turns have lost, divided by the slope.

**Declined**: refusing where the replay at `Interval` encloses the end wider
than the headroom. At the least ε the last place of a 1 km coordinate is
already about a twelfth of ε.

**What closes it**: such a corner is placed within the headroom, or the step
says that it is not.
