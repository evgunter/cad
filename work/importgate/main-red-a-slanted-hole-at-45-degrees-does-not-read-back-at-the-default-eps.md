---
id: main-red-a-slanted-hole-at-45-degrees-does-not-read-back-at-the-default-eps
kind: issue
title: Main red: a slanted hole at 45 degrees does not read back at the default ε, its section's march undecided at an edge's end
status: open
opened: 2026-12-29
---


Seen by the nightly of 2026-12-29, run
[52457101177](https://github.com/evgunter/cad/actions/runs/52457101177)
(main `ea04d4236`), and locally on a later main (`06d86624f`), at the
default ε. The row is in the slow set, so a PR's gate does not run it.

`step-import` `a_drilled_rod_read_back_shells::a_corner_nearer_the_far_side`
(`crates/step-import/tests/a_drilled_rod_read_back_shells.rs`) refuses at the
import, before any shell:

> edge #236: whether the march of the section of an edge's surfaces has gone
> past the edge's own end is undecided: margin -8.837730660574833e-9 lies
> inside the ambiguity band (1e-9, 1e-8)

This is the march's exit of
`work/importgate/an-edges-section-is-cut-at-the-edges-own-end-and-refuses-at-some-bands.md`,
met at the default ε by a body that this repo draws. The row's helper stands
down for that refusal only where ε is over 1e-7
(`crates/step-import/tests/common/mod.rs`, `read_back`), so here it fails.

It is new at the default ε: the nightly of 2026-12-28, run
[52231440220](https://github.com/evgunter/cad/actions/runs/52231440220)
(main `2d867c8eb`), passes it there, and refuses at 1e-6. So a change between
those two mains moved the march's steps, or the drilled body that is written
out. Which one is not looked for.

## Done when

The row reads back and shells at the default ε, or the change that moved it
is named and the row's body is one whose march is decided there, with this one
listed in the row above.
