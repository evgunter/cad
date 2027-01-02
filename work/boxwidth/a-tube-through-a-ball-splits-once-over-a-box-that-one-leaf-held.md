---
id: a-tube-through-a-ball-splits-once-over-a-box-that-one-leaf-held
kind: issue
title: A bored tube through a ball, its wall moving a micron, takes two leaves where one certified, a reading of a span's end left open
status: open
opened: 2026-12-25
priority: P3
cost: M
---

**The document.** A ball of radius 0.4 at the origin, revolved about `y`,
less a tube along `z`, 1 long and centred on the ball: outside `x` in [-0.09,
0.15 + s], `y` in [-0.05, 0.17], and its bore `x` in [-0.03, 0.09], `y` in
[0, 0.12]. `s = 0 ± 1e-6`, default ε.

- With PR 11156 and what follows it on main at fd87bd8bc9 (fd698a7933) the
  box certifies in one leaf.
- With main at b523ed19dc (9571a4323a) the whole box leaves one reading open,
  `geom_brep::SpanRead::EndChord` over [0, 1.08e-9], and it certifies in two.

**Who asks, and why now.** One reading is left open, by a path that reads an
island's winding (`chord_join::path_island_winding_closed_by`, in the join's
`ring_run_turn`): a crossing of the path stands within the zero of an edge's
end at some members of the box and in the band past it at others. The paths go
through `climb_agreeing`, which since PR 11053 answers past a reading in band
only where every member leaves it undecided. With that one rule switched off
the box certifies whole. So it is the rule at work, and no defect of it: a
member may decide that path, and nothing shows the box what it would say.

**What could take the leaf back**: a path that no member can decide against
the rest is no reason to split. An island lies in its face, so the paths agree
wherever they are decided, and the ladder checks that because the boolean asks
before any gate has placed the island (`IslandReading::read_paths`). An
argument for that premise there would let one decided path answer.
