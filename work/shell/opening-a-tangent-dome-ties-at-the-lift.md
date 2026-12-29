---
id: opening-a-tangent-dome-ties-at-the-lift
kind: issue
title: shell_open through a tangent dome refuses TogetherAxialCorner: the sphere and cylinder that touched cross at two stations, only one on the designated face
status: open
opened: 2026-10-08
priority: P3
cost: M
refs: [shell-of-a-tangent-dome-refuses-at-the-axial-corner]
---


`topo::shell_open` of `common::shell_operands::domed_vessel(0.5, 0.6)`
designating its two hemisphere half-faces, at `t = 0.05`,
`Tol::witness()`, refuses at the lift:

    TogetherAxialCorner { what: "two surfaces that touched here cross on both
      sides of the corner once they are moved, so which crossing the offset
      keeps is not determined" }

The opening moves the cavity's sphere (`0.45`) back to `0.5` with the
cavity's cylinder (`0.45`) held, and the two now CROSS at stations
`0.6 ± √(0.5² − 0.45²) = 0.6 ± 0.218`, symmetric about the old corner
on the equator. A corner keeps the sense in which its two curves crossed
(`offset_axial::meet`), and these two touched, so they had none.

Only the upper crossing lies on the designated face's own window (the
hemisphere is `y ≥ 0.6`); the lower one is on the sphere's other half,
where the face does not reach. The moving chart's own window, or the side of
the corner that the counterpart face lies on, would answer it. Opening the
floor of the same body builds today.

Pinned in `sweep`'s
`shell_curved_mouth::opening_a_tangent_dome_refuses_a_touch_that_opens_to_both_sides`,
which is also the row keeping the genuine tie refusal reachable.

- 2026-11-02 — moved from SHELF to SHELL by `git mv` when SHELF merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and SHELF had fallen far under it).
- 2026-12-28 — the refusal is now `ShellError::NoFlatEnd` with
  `NoFlatEnd::Smooth`, with this corner's tie as its evidence, and names the
  square end (PR 12068). `crates/geom-brep/README.md` O4 (*Opened*, *Flat*)
  says that a flat wall has no place to end where the two faces run smoothly
  together (here two tie, and neither is the one), so opening the dome flat by a tie-break is no longer wanted.
  What opens it is
  `work/shell/a-wall-does-not-end-square-at-an-opening.md`.
- 2026-12-29 — the square mode opens it (PR 10930), with a flat ring round the
  dome's foot: `a_tube_opens_at_its_dome_with_a_flat_ring`
  (`crates/sweep/tests/shell_square_ends.rs`).
