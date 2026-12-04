# EMBEDCHART — design problem: a cell whose side holds a reflex corner's vertex

**You are a designer.** Read `docs/prompts/designer.md` in full first.
It binds you, including its report format (`## For Ev`, `## For the
orchestrator`, ≤150 lines). Then read:
- `CLAUDE.md`;
- `docs/DESIGN.md` (certification, intervals, the pcurve/chart model);
- `work/embedchart/program.md`;
- the row
  `work/embedchart/zero-of-reads-local-where-a-shared-vertex-is-the-corner-of-no-one-clip-pair.md`,
  whole body, especially "Traced, and the half that is fixed" and "The
  convex half landed";
- PR evgunter/cad 8046's body (`gh api repos/evgunter/cad/pulls/8046
  --jq .body`), which fixed the convex half.

Read the tree at main `ac5aa9563a9572612317174f32888ee1f372bc54`.

## What needs deciding

In `present_chart_in` (`crates/topo/src/injective.rs`), a cell whose
side holds a **reflex** corner's vertex reads `Local` at every depth:
the face fills the cell, the line the cell's side lies on is covered by
its edge on one side of the vertex only, and the face goes on across
the line past the vertex, outside the cell. Presenting the cell
(the face fills it, so the cell itself is sound) turns the exit into a
presented pair that no separator parts (`split:unparted` at depth 40 on
the coaxial seam's, the bar's, the box edge's and the one-face torus's
pairs). No zero names the vertex: it lies mid-side, the shared edge
leaves it away from the cell, and `Zero::Through` is read only where
the pair shares no edge in reach and the side is a straight line's.

Decide **whether to present such a cell, and with what zero**, so that
some separator can part the pair soundly; or why `Local` is right and
what then certifies these bodies (a smaller cell? a reading at the
vertex?). Every cell shape must end read with a soundness argument or
refused for a stated reason. Say what it costs and what it certifies.

## Why it is not obvious

- `Zero::Through` is limited to straight sides and to pairs sharing no
  edge in reach. Find why, and whether a meridian circle's side or a
  shared edge in reach breaks its argument or only its implementation.
- The partner is often presented by a side or a past curve; the
  separators that could part them (`departure`, `graph_of`, the planes)
  each need something specific of the zero. Find what.
- The rounding of the end (cells straddling the vertex by ulps; the
  open row
  `a-clips-edge-end-a-rounding-wide-at-interval-reads-as-reaching-the-cell-past-it`)
  is adjacent: say whether your reading takes it too.
- Witnesses: `germ_circle_torus::a_coaxial_seam_on_the_torus_is_placed_by_its_arc`,
  the three `germ_plane_torus_chord` corner tests, and 2 of
  `parallel_cylinder_join::a_seam_lying_on_the_other_wall_joins_along_the_carried_ruling`'s
  refusals. Re-measure them on main first; 8129 and 8138 have landed
  since the trace.

## Mechanics

You run alone in a cloud session. Read, grep, and if it helps build and
run probes on a throwaway branch `embedchart/design-reflex-<your
letter>` based on `ac5aa9563a9572612317174f32888ee1f372bc54`. Use the dev profile at opt-level 1 for the
`all` test crates; release builds run out of memory here.

Never end your turn with a build of yours running. Commits carry no
Co-Authored-By trailer, and your report does not name your model. Do
not open a PR or comment on GitHub. Your final message is your report.
