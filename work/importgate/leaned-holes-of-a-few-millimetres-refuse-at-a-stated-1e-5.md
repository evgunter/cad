---
id: leaned-holes-of-a-few-millimetres-refuse-at-a-stated-1e-5
kind: issue
title: import: two holes of a few millimetres that cross, one leaned, refuse in one file of four at a stated uncertainty of 1e-5 m
status: open
opened: 2027-01-02
---

Found while drawing cases for PR 11562 (2027-01-02), on its branch.

A slab of 8 x 8 cm, 6 to 20 mm thick, an upright hole of 3 to 8 mm radius, and a
second of the same range, leaned by up to 0.5 rad and set up to 1 cm aside. Written
by us and read back, at our own ε and with a stated uncertainty of 1e-5 m:

| | reads tried | refuse at our ε | refuse at 1e-5 m |
|---|---|---|---|
| ε 1e-9 | 199 bodies | 0 | 50 |
| ε 1e-6 | 142 bodies | 3 | 30 |

Of the 80 at 1e-5 m: 48 say that where an edge's surfaces meet is undecided, at the
run's band (`BuildQuestion::Meeting`); 22 that how they meet is undecided, at the
file's (`Reading::EdgeSection`); 7 that the printed middle names no one component
of the section; 2 fail the at-rest gate; and 1 reads two surfaces' distance in the
band. The uncertainty is a three-hundredth of the smallest radius here, and its
escalation a thirtieth, so some of these may be honest. Which are was not read, and
main was not compared.

## Done when

Each of the five kinds is either read, or shown to be undecided at what the file
states.
