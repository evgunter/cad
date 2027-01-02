# SKETCHING — the plan

Build what Ev approved on PR 11481 (DESIGN `[sketches]`; W1 to W9 in
`crates/editor-core/README.md`).

| Row | What | Waits for |
|---|---|---|
| `a-number-drawn-in-a-profile-is-kept-apart-from-one-that-was-meant` | sketched and held numbers, and the drawing | nothing |
| `equations-are-solved-along-a-path-from-a-witness-with-a-proof` | the solver, as a pure function (`geom_core::homotopy`) | landed, PR 11573 |
| `a-profile-states-relations-between-its-own-pieces` | relations, and what is loose or said twice | the first row, and SELFREF's reads of pieces |
| `a-rough-profile-gives-its-pieces-without-judging-its-joints` | pieces of a rough profile | REPEAT's walk |
| `a-sketch-has-no-constraint-solver` | evaluation solves a sketch | the four above |
| `python-writes-drawn-numbers-and-relations` | Python | `a-sketch-has-no-constraint-solver` |
| `a-relation-establishes-what-it-says-to-coincide` | the lint | `a-sketch-has-no-constraint-solver` |
| `the-viewer-has-no-sketcher` | the sketcher, first version | `a-sketch-has-no-constraint-solver` |
| `an-assertion-checks-a-measure-inside-a-profile` | an extra relation kept as a check | `a-sketch-has-no-constraint-solver` |
| `the-sketcher-guesses-relations-mirrors-and-trims` | the sketcher's later parts | the first version |

The first two are independent of each other and go first. The first is
also of use alone: a profile drawn by clicking says which of its numbers
were only drawn.
