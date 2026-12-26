# What a step of each cap costs, in time

A measurement, and no change to the kernel. Read first, on this branch,
`briefs/implementer-common.md`, and on main the clause `[failure]` of
`docs/DESIGN.md` from "A cap decides whether there is an answer, never
which", and `crates/geom-core/src/work.rs`.

## The question

Ev, on PR 11000 (2026-12-26): "it does seem more convenient to keep the
caps. can we at least estimate how long each step will take? if we can make
the cap sort of correspond to time at least in an order of magnitude sort of
way, then it would simplify things".

So: **for each cap that a question can reach, how long does one of its steps
take, how far does that spread from body to body, and what is the spread made
of?** Today's claim that the same step can cost hundreds of times more on
one body than on another rests on two readings of one search (the embedding
walk) from two different harnesses, about 1 ms and about 0.3 s. In the second,
each step ran a refinement of its own that nothing counted.

A cap stays a *count*: whether a document builds must not depend on how fast
the machine is. What is asked is whether a count can be chosen that
tracks time.

## What to measure

Work on a scratch branch, `scalar/what-a-step-costs`, that never merges. A
switch that scales every cap, and scripts that run and compare, are on
`scalar/cap-switch-scratch`; its list of the bounds is worth starting from,
though main has moved.

1. **For every question that spends a cap** (`Counter`, `Descent`,
   `bisect::Budget`, and the depth and cell bounds that still keep a counter
   of their own): the cap's name, its size, what was spent, how it ended
   (answered, stalled, cap reached), the seconds from its start to its end,
   and the scalar it ran at (`f64`, `Interval`, `Sym`, a dual). Nested
   questions: the seconds with and without what lies inside, and which question
   it lies inside.
2. **In an optimized build**, one test or one demo at a time on a quiet
   machine, on: the demos, the corpus, the slow rows of `topo`, `sweep` and
   `geom-brep` that take longest, and the twisted loft's shell (turned 0.6,
   shelled 0.05 m, ε 1e-9), refused in 2 s at factor 1 and built in 400 s at
   factor 2. Say where those 400 s go, and how much of them is spent under no
   counter at all.
3. **For each cap a table**: how many questions, nanoseconds for a step at the
   10th, 50th and 90th percentile and at the most, and the seconds that the whole
   cap would take at the median and at the 90th. Name the body at each end.
4. **What the spread is made of.** Try to explain it, one factor at a time, and
   say how much each takes away: inner searches that nothing counts;
   the size of what is read (control points, degree, knot spans); the scalar;
   a memo's hits against its misses; allocation. A regression over the
   recorded questions is enough.
5. **One unit for all.** Try two or three cheap counts that could stand for
   work anywhere (margins decided, spline evaluations weighed by control points
   touched, arithmetic operations of the scalar), counted at the leaves. For
   each: nanoseconds for one, and its spread over all the questions together. Does any
   stay within a factor of ten from the 10th to the 90th percentile, and at the
   most? What would counting it cost in time?

## What to report

- **First, within your first piece of work:** the offset surface's fit, the
  embedding walk and the volume's quadrature alone, in ten lines. Then the rest.
- Then a report of at most 150 lines on the branch, `briefs/reports/`-style, with
  the tables, and the raw records as a file beside it. Each number with the
  commit, the build and the machine that it was taken on.
- Say plainly what a step is for each cap, in words that somebody who
  has not read the code can follow.
- **Facts and not a design.** If the numbers point at one, say so in a line.
- A search found to do much work that no counter sees is a finding of its own:
  its `file:line`, the body, and the seconds. I file it.
