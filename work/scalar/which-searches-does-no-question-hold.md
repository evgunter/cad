---
id: which-searches-does-no-question-hold
kind: unit
title: Every search runs inside a question: the work that no question holds today is traced, and each loop of questions is placed
status: dispatched
opened: 2026-12-28
priority: P1
cost: M
---

`docs/DESIGN.md` `[failure]` puts one cap on each question, and says that a loop which asks
questions, and whose length the input does not fix, is itself a search. Both have to be true of
the code before the cap ends anything (Ev, PR 11000, 2026-12-28).

**Done when** each of these is answered, by reading and by the recorder on
`scalar/what-a-step-costs`, and the answers stand here:

- What the 43% of the shelled loft's work is that ran under no question (13.1 billion in all;
  17% in `sweep`'s suite, 89% in the corpus): which of it is fixed by the input, and which is a
  search that nothing holds.
- Which loops ask questions with a length that the input does not fix. `Banked::closed_loops`
  (`geom-brep` `ssi/handle.rs`) is the first to read.
- Whether any validity check, taken whole, has a search over all its parts, or is a list whose
  length the body fixes. The loft's is 5.6 billion, over the cap, so it must not be one question
  by accident.
- The dearest questions of the kernel's own at ε 1e-12. The cap of 4 billion comes from runs at
  1e-9, whose dearest answer is 1.05 billion. If one at 1e-12 comes within a factor of two of
  the cap, say so.
