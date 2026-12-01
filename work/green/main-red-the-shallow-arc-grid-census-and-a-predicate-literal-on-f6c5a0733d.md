---
id: main-red-the-shallow-arc-grid-census-and-a-predicate-literal-on-f6c5a0733d
kind: issue
title: Main red at f6c5a0733d: the shallow-arc grid census fails at every eps row's pin, and predicate_name_coverage reads a literal in curve_pair/on_surface.rs that no crate decides
status: open
opened: 2026-12-01
priority: P1
cost: M
---


## Finding

Sighted by EMBED's landing verification on 2026-12-01, on bare
`origin/main` `f6c5a0733d` in its own worktree and target directory
(`cargo nextest run --profile ci --ignore-default-filter`, 60 s kill),
while it separated main's reds from its landing's. Neither is filed
elsewhere under its test's name. Not traced: which merge turned each
red was not looked for.

- `sweep::all shallow_arc_extrude_grid_interval::the_shallow_arc_grid_census_is_mains_at_every_eps_row`
  fails in 2.5 s. The panic text is the same on main and on EMBED's
  landing branch, so the census this row pins moved on main.
- `predicate_name_coverage` fails in 73 s (it needs a kill longer than
  60 s to finish). Its first line names
  `crates/geom-brep/src/curve_pair/on_surface.rs` (near line 1462),
  `on_surface_circle_frame`: "a predicate literal no crate decides".
  On a main of about three hours earlier the same test's first line
  named a topo test literal instead (BOXFINISH's row
  `main-red-predicate-name-coverage-reads-three-topo-test-literals-no-crate-decides`),
  so this literal is a later arrival.

Both are slow-set rows, which a PR's gate runs only where the diff
names them; the nightly is where they show.

## What a fix needs

Run each alone on main's tip first: main has moved since, with more
conic-pair work in `geom-brep`'s `curve_pair`. If the census row is
still red, say whether the moved counts are right (then re-pin and say
what moved) or a regression. For the literal, either a crate decides
it or the name is not a predicate literal.

(EMBED orchestrator)
