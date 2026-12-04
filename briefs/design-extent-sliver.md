# EMBEDCHART — design problem: a curved face's extent overhanging its own line at Interval

**You are a designer.** Read `docs/prompts/designer.md` in full first.
It binds you, including its report format (`## For Ev`, `## For the
orchestrator`, ≤150 lines). Then read:
- `CLAUDE.md`;
- `docs/DESIGN.md` (certification, intervals, the pcurve/chart model);
- `work/embedchart/program.md`;
- the row
  `work/embedchart/a-cell-just-past-a-curved-faces-line-keeps-a-sliver-of-its-extent-with-no-zero.md`,
  whole body.

Read the tree at main `ac5aa9563a9572612317174f32888ee1f372bc54`.

## What needs deciding

At `Interval`, a curved face's cell lying just past one of its own
lines, by the touch, keeps a sliver of the face's extent (1e-14 to
1e-13 of a turn) presented with `Zero::None`, which no separator parts
at any depth. At `f64` the same bodies embed. The row names two
readings that close it, and leaves the choice open:

1. **The extent off its lines** (`clearance::extent_of`,
   `crates/topo/src/clearance.rs`, EMBEDWALK's territory): on an axis
   where a held line bounds the face at the extent's end, take that
   line's enclosure as the end, not a moving row's looser end enclosure.
2. **The touch at a convex corner** (`present_chart_in`,
   `injective.rs`, EMBEDCHART's): a line with the cell outside it by
   the touch says the cell holds none of the face, where every line the
   cell is inside meets it at a convex corner and the cover
   (`sides_are_the_faces`) holds.

Decide which (or a third), with a soundness argument for every cell
shape it changes, what each costs and certifies, and who else reads
`extent_of` (reading 1 moves every consumer of the extent, not only
this certificate).

## Why it is not obvious

- Reading 1 tightens a shared quantity: find every reader of
  `extent_of` and whether any relies on the extent's looseness.
- Reading 2 adds a premise to the touch test; find what "convex" must
  mean at `Interval` when the corner's two lines are themselves
  enclosures, and whether a reflex or undecided corner can pass.
- `chart_slack` in `sheets` already concedes some rounding; say how
  the chosen reading relates to it.
- The witnesses are in the row's tables (three sweep `Interval` tests
  and two legs of
  `a_rounded_cylinder_cut_clear_of_its_torus_is_embedded_in_every_pose`).
  Re-measure them on main first: some may have moved since 2026-12-02.

## Mechanics

You run alone in a cloud session. Read, grep, and if it helps build and
run probes on a throwaway branch `embedchart/design-sliver-<your
letter>` based on `ac5aa9563a9572612317174f32888ee1f372bc54`. Use the dev profile at opt-level 1 for the
`all` test crates; release builds run out of memory here.

Never end your turn with a build of yours running. Commits carry no
Co-Authored-By trailer, and your report does not name your model. Do
not open a PR or comment on GitHub. Your final message is your report.
