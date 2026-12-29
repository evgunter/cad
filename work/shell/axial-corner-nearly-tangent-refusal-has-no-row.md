---
id: axial-corner-nearly-tangent-refusal-has-no-row
kind: issue
title: the axial corner solve's no-resolvable-pair refusal (nearly tangent outside the band, parallel, or missing) has no door-built row
status: open
opened: 2026-10-08
priority: P3
cost: M
refs: [shell-of-a-tangent-dome-refuses-at-the-axial-corner]
---


`topo::offset_axial::solve_corner` refuses `TogetherAxialCorner` with
"no pair of the surfaces here meets transversally enough to resolve
this corner against the edges that end at it — they are nearly tangent,
parallel, or they miss" when no profile pair passes the conditioning
meter and none carries the corner. No test
reaches it.

The tangent bullet (`sf2b_axial`) was its one row: a line–circle pair
too ill-conditioned to resolve. Since the tangency fallback, that pair
takes its foot and the bullet hollows. What could still reach it:

- a line–circle pair nearly tangent OUTSIDE the band, yet with
  `det·arm` inside it — `det ≈ √(2·gap/r)` makes that need a gap of
  about `r·band²/(2·arm²)`, below the band, so for line–circle it may be
  unreachable at sane arms;
- two parallel line profiles (two coaxial walls, or two stations, at
  one corner);
- a pair that misses.

The module doc's ledger names it as having no row. The item is a row
that reaches it, or a demonstration that one of the arms above cannot be
reached and its refusal text narrowed to what can.

- 2026-11-02 — moved from SHELF to SHELL by `git mv` when SHELF merged into SHELL, id and body unchanged (the track budget now counts only P0, P1 and unbanded rows, and SHELF had fallen far under it).

**2026-12-28.** The refusal has a door-built row by another way, two arcs
that meet at an angle (`axial-corner-solves-no-circle-circle-pair`). The
three ways above still have none. The line and circle pair no longer takes a
foot: within the band of tangency it carries the old corner, and the refusal
is left only where the two moves part the surfaces.

**2026-12-29** (`shell/axial-corner-pairs`). Two arcs at an angle build, so
that way is gone. The refusal now says that no two of the surfaces cross
clearly beside the corner once they are moved: they have parted, they only
touch, or they run along one another. A door-built body reaches it where one
wall of a joint is held or moved less: a turned outline opened at a flat end
that an arc leans on (`shell_smooth_joints`, whose `shells` asks for this
class where the pieces part). Two parallel lines at one corner still have no
row.
