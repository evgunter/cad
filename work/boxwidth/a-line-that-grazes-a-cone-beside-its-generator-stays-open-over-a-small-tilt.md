---
id: a-line-that-grazes-a-cone-beside-its-generator-stays-open-over-a-small-tilt
kind: issue
title: A line that grazes a cone beside a generator stays open over a tilt of 1e-8 at Sym, where it closed before the cone's one-way test
status: open
opened: 2027-01-02
priority: P2
cost: M
refs: [11982, 12440]
---

Box 6497 of 8,000 that the review of PR 11982 drew (`rv_box`, seed 0x258102b23dcf52dd), at `Sym<Interval>`, ε 1e-9.
Read with the code of PR 12440 (0cc38ed46ac), which has the cone's one-way test. Main at 1968fa25bf has not, and
closes it.

**The pose.** A cone about `z` with its apex at the origin and slope 3. The line touches its wall at slant
1.505452845681789 and azimuth 0. Its direction is the generator's there, moved by 0.0018745921274065096 along `y` and
made a unit one. The run is from -0.20863837657312842 to -0.034773062762188056, so the touch is past its end. The
generator's polar angle moves by ±1e-8.

**What it reads.** `curve_face::cross` answers one meeting at the run's stop, joined to it, and a touch, over the box and
at its middle, before and after. After, `EdgeFacePose::ConeAcross` stays undecided on the record beside the answer. Some
of the 13 to 19 members that the draw samples read otherwise than the middle one does, or leave a question of their
own.

**What it weighs.** It is the one box of the 8,000 that main closes and that code does not, once the far end's width is
out of the root (`boxfinish/probe-12440-far-end`). That code closes 2,640 that main leaves open. No answer is wrong.

**Not known**: whether anything rests on the open test where the rungs answer a touch. If nothing does, it can be let go
and the box closes (`pose.rs`, `line_cone_read`, whose graze says that the test may be rested on).

**Done when** the box closes, or the row says which member reads otherwise because of the test.
