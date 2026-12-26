---
id: a-union-over-two-blocks-within-the-band-builds-in-one-member-order-and-refuses-naming-in-the-other
kind: issue
title: A union of an assembly of two blocks that touch within the band, and a long ridge along their seam, builds with the blocks in one order and refuses in naming in the other
status: open
opened: 2026-12-25
priority: P2
cost: M
---



Found while driving PR 10991's cure, and the same with that cure taken out.

**The document**: two blocks, the first `1..1.5` in x and y and `0..0.5` in z,
the second beside it from x = 1.5 to 2, extruded with a slide so that its side
leans 0.6 ε into the first at z = 0.5. They are assembled. The tool is a prism
along z from −30 to 30, extruded with a slide that keeps one edge between the
two sides: the edge passes (1.5, 1.25, 0), and the tool's two faces leave it at
150° and 215° from +x. The union of the assembly and the tool:

| The assembly's order | Result |
|---|---|
| the straight block first | builds, at the volume it has over flush blocks |
| the leaning block first | refuses, `Naming(Escalated)` |

Eight of the 33 poses drawn like it do so, some in one order and some in the
other: the tool's bearings and the lean vary. None did with a tool 1 long
either way. No pose built under two sets of names.

An escalation this near the band is no wrong answer. That the order of an
assembly's members decides whether there is one is the finding
(DESIGN `[operations.operators]`: member order is not precedence). **Not looked
into**: which reading in naming escalates. The margin in the refusals seen is
twice the lean, 1.2e-9 at 0.6 ε.
