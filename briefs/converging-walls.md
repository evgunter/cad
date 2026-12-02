# EMBEDCORNER — a cell holding two converging walls (implementer brief)

Unit: `work/embedcorner/a-cell-holding-two-converging-walls-is-left-to-a-smaller-cell-that-never-comes.md`
(P0, M; the tangent case may be H). Branch `embedcorner/converging-walls`.
Review tier: **dual** (two reviewers): a new presentation whose soundness
rests on two graphs bounding a face's part of a cell, the shape of reading
whose last attempt on a neighbouring row was unsound.

Read first, in full: `docs/prompts/implementer-discipline.md` (binding),
`CLAUDE.md`, `work/embedcorner/program.md`, the unit's row, and the module
docs of `crates/topo/src/injective.rs`.

## Re-measured on main (2026-12-02)

12 census tests (the row's 11 plus a second of `split_section_rings`),
all refusing at the gate, all at `f64`. Ten exit at `beside_curve`'s last
arm (`None => Local`) at depth 40, on the plane, the cylinder or both.
Two moved: `split_section_rings::a_split_across_a_ringed_wall…` exits
only at `departure`'s both-stuck return at depth 0 (both faces
`Structural` at the unread-corner arm — EMBED's PR 7974 changes that
return, so it is not yours), and
`tang_circle_cylinder::parallel_cylinders…` mostly at a cylinder `Local`
in `present_chart_in` against the unread-corner arm. Whether each of the
ten refusing cells holds two converging walls was not re-printed.
Harness: `origin/embedcorner/remeasure-main` (census door `TMP_GATE`,
per-site stamps), results `measure/remeasure-main.md`; take what you need
into a `MEASUREMENT ONLY` branch of your own, never the unit's branch.

## What to do

1. **Trace first.** For each of the ten, print the refusing cell's walls
   and sort the tests by the shape the row names: two walls converging
   with no vertex of theirs in reach (tangent), or a corner plus a third
   wall in reach, or something else. Put the table in the PR body.
2. **Build the readings.** A corner with a third wall in reach: the
   corner presentation, with the third wall read as a wall. Two walls
   converging with no vertex in reach: the face's part of the cell
   between two graphs over one axis. Zero-angle corners and tangencies
   of two boundary edges are valid bodies these tests build as finished
   results, so they are owed a reading; where a contact is genuinely
   beyond what can be certified, that is a refusal with its own named
   reason, not `Local`.
3. If the tangent case proves hard (H), land the corner-plus-third-wall
   reading and whatever of the tangent case is sound, and file the
   remainder as its own row on this program's slate with its witnesses;
   say so in the report. If a genuine design question surfaces (two
   defensible answers that change what is certified), finish what is
   unambiguous and report it rather than deciding.

## Base and the sibling lane

Branch from `origin/embedcorner/reach-preamble` (PR 8024, in review),
which stacks on EMBED's `embed/stuck-typing` (PR 7974). Open your PR
with base `embedcorner/reach-preamble`; merge (never rebase) as it moves;
retarget when it lands.

**A sibling lane is live on the same ground**: `embedcorner/curve-corner`
(`a-corner-of-two-curves-is-read-as-no-run`) reads a corner whose next
edge is another curve, as one run through the vertex. Yours is the
cell's walls in `beside_curve`'s last arm and the corner with a third
wall. If you change how `present_corner` or `beside_curve` choose among
their arms, say so in the PR body and your report.

## What must hold

- Every new presentation is sound: a red unit row for each way it could
  present the wrong side (a mutant that drops the test making it sound,
  run and reported), and the census door's verdicts never move from
  `Crosses` or a pinned refusal to `Embedded`.
- Body rows for each shape, in the program's five poses at both
  scalars, or pinned refusing at a named exit (`program.md`).
- Before and after through the census door: the twelve tests, and the
  tour walk (`demos/tour`, `embed_walk`). Report what moved.
- §5: the sweep, its blind spot, the hit list.

## Mechanics

As `briefs/curve-corner.md`'s Mechanics, with lane name
`embedcorner-converging-walls` (worktree
`~/.local/share/cad-work/embedcorner-converging-walls/`, target
`/home/user/embedcorner-converging-walls-target`, scratch
`~/.local/share/cad-work/embedcorner-converging-walls-scratch/`), PR
title `embedcorner/converging-walls: …`, territory against
`origin/embedcorner/reach-preamble`. Do not merge.

## Report

≤150 lines: PR and head sha; the trace table; each reading and why it
is sound; the mutants; what moved; the sweep; rows filed; CI state; any
design question.
