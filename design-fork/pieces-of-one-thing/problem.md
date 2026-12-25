# The problem (the same text for every designer)

**A selection of a face or an edge can carry over, in silence, to one piece
of what was selected, after an edit that divides the thing.** Two shapes are
known. Both are on main today for an edit of a value, and an open PR
(10961, `perf/names-pass-through-what-continues-a-body`, which makes a cut, a
blend and a shell pass on the names of what they keep) lets an inserted
operation reach them too, where main refuses only because every name changed.

1. **A divided seam.** Two box tools whose left walls lie in one plane cut a
   plate. The edge along that wall is selected. A hole is slid so that it cuts
   the edge in two. One piece runs along the part of the wall that both tools
   made, the other along a part that one tool alone made. The selection
   resolves to the first. Row, with the measured case:
   `work/borders/a-seam-along-a-merged-wall-that-is-divided-keeps-its-name-on-one-piece.md`
   on PR 10961's branch (`git show origin/perf/names-pass-through-what-continues-a-body:<path>`).
2. **A divided face.** A plate 12 x 4. An L-shaped slot, one tool, cuts off
   the land x 0..4, y 0..2, which is selected. A notch x 1..2, y -1..2.2, made
   before the slot, then divides the land. The selection resolves to the piece
   x 2..4 and says nothing of x 0..1. Evidence:
   `opus-first/perf-1224/pr-10961/R1-second.md` and its `probes/` on the
   branch `analysis/opus-first/perf-1224`.

**What needs deciding**: what a name of a piece should say, or what a
selection should ask, so that a person whose selected face or edge has been
divided is told so; and what the names README's rules (N1 to N5) have to say
for it. "Nothing" is an answer if you can argue it.

**Why now.** The names README, N1, says that where the thing is divided "the
name does not resolve, and says so". Ev approved that sentence (PR 10510).
Neither shape does it.

**Where to look**
- `crates/editor-core/src/names/README.md`, whole; `crates/editor-core/REFERENCES.md`
  or wherever DM3 to DM6 stand; `docs/DESIGN.md` for the naming clauses.
- Code: `crates/editor-core/src/names/` (`emit_topo.rs`, `emit_union.rs`,
  `borders.rs`, `pieces.rs`, `table.rs`, the resolver), and on PR 10961's
  branch `NameTable::denotes` and the record of a shortened edge.
- PRs, their bodies and Ev's comments on them: 10510 (the naming rule), 10961,
  10515 (how a list leaves a member out), 10768 (N2's sentence on a wall's
  borders), 11085 (lineage of lost regions, open).
- Rows beside it: `work/borders/*.md`, `work/refs/*.md`.
