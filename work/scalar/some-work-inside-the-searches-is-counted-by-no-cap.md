---
id: some-work-inside-the-searches-is-counted-by-no-cap
kind: issue
title: some work inside the searches, and beside them, is counted by no cap
status: open
opened: 2026-12-27
priority: P2
cost: M
refs: [11000]
---

(Found by the measurement for PR 11000, `stepcost/REPORT.md` on
`scalar/what-a-step-costs`, at main `02e2b622d81`. Release build, one thread, 2.1 GHz.)

## What

`docs/DESIGN.md` `[failure]` has each question state one bound on its work. These
pieces are bounded by the code ("finite"), but no cap sees them, so a cap that is
sized to a time would miss them.

| work | where | measured |
|---|---|---|
| a polynomial spline face over a whole rectangle, read by the exact rule and reported as `spent: 0` | `exact_face_rounds` and `exact_face_cells`, `crates/geom-brep/src/props/quad/patch.rs` | 61 s over 36 faces of 386 control points in the demo tour, 2.1 s the dearest |
| the first hull of a found curve | `subdivide`, `crates/geom-brep/src/ssi/certify.rs` | 84 s in 99,473 questions that charged nothing |
| an image's first build, and a wedge's | `crates/geom-brep/src/carrier_image.rs`, `crates/topo/src/edge_wedge.rs` | 16.8 s and 7.5 s |
| the closed-form checks of a body's structure | `structural_via`, `crates/topo/src/validate.rs` | 74 s in `sweep`, 38 s in the tour, 59% of the corpus's measured time |
| the ladder of tube radii | `climb_tube`, `crates/geom-brep/src/ssi/certify.rs` | 121 s in `geom-brep`'s slow rows, 38 s of one twisted loft |
| each face read once more at the end of a volume | `rederive`, `crates/topo/src/props.rs` | 6.5 s in `sweep`, 8.0 s in the tour |
| a wall's speeds, read over every cell again each time that the wall is wrapped | `chart_speeds`, `crates/geom-brep/src/ssi/enclose.rs`, from `mint` in `ssi.rs` | 22% of 117 stack samples of the loft |

The volume's **first reading** of each face is the largest (316 s of the tour's 919 s
measured) and is **not** owed: a measurement always reads its surface once, whatever
it costs (`[tolerance.measure]`, ruled on PR 9813). The rectangle lanes' area pass is
in `work/quad/the-rectangle-lanes-area-passes-are-not-in-the-work-they-spend.md`.

## Owed

- For each, charge it to the question that it works for, or say on its page why a
  cap need not see it. `structural_via` answers no search, so the second may fit it.
- `chart_speeds` is work repeated and not only uncounted: keep the reading with the
  boxes that it was read from, if a measurement bears out the samples.
- If PR 11000 ends in one unit for every cap, a count taken in the arithmetic would
  see most of these by itself. So wait for that before charging them by hand.

Line numbers move; the names are the citation. What was not measured: `topo`'s
`tests/all`, `die_composed_tour`, `cut_cylinder`.
