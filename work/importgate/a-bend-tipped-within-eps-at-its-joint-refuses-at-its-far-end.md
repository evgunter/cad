---
id: a-bend-tipped-within-eps-at-its-joint-refuses-at-its-far-end
kind: issue
title: A pipe's bend stated tipped by a fraction of ε over its own ring joins its neighbour, and the file refuses at the bend's far end, which the tip carries past ε
status: open
opened: 2026-12-24
priority: P2
cost: M
---


Found by PR 10588 and its review (`review/PR-10588/report.md` on
`importgate/review-pipe-bends`, MINOR 3), at ε 1e-9.

A file states a pipe of two bends and one bend's axis tipped by a
fraction of ε over that bend's own ring. The joint is read at the tube
(`crates/geom-brep/src/section_circle.rs`), where the tip is within ε,
and it joins. The tip carries the far end of the same bend by up to its
whole ring's length of it, so the wall there stands about ε or more off
the edges that the file states, and an edge there refuses.

| a tube of 0.25 m, into a 0.3 m ring | tip | answer |
|---|---|---|
| from rings of 5, 20 and 100 m | 0.1 ε and 0.3 ε | imports |
| the same | from 0.6 ε | refuses at the far cap, a generator, or the check that two parts touch; 0.6 ε toward 2 rad after a quarter turn imports |
| from 5 m | 0.9 ε | refuses: the far outer rim is about 1.5 ε off its edge |
| from 1 m, toward 2 rad | 0.3 ε | whether the walls cross at an angle is undecided |

No file that the kernel wrote is known to do this: its walls and edges
agree to a rounding. The refusals are true of these files, whose
statements miss by more than ε at one end. What is open is whether they
should import where they miss by less than the band's upper end.

## What would close it

A ruling that such a file is refused as the file's ambiguity, with each of
these refusals saying by how much its statements miss, or a reading at
the far end that joins them. The files are
`a_bend_tipped_within_eps_joins_a_much_larger_ring`'s
(`crates/step-import/tests/a_bent_pipe_round_trips.rs`), at a larger part
of ε.
