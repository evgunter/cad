---
id: a-moving-foots-bracket-is-found-by-trying-every-width-from-one-unit-up
kind: issue
title: Over a box, a foot's bracket is found by trying each width from one unit up, and forty of them climb the symbolic ladder to no answer
status: dispatched
opened: 2026-12-27
priority: P1
cost: M
branch: ovoid/plane-instance
---

**The cause.** `proved` (`crates/geom/src/curves/one_foot.rs`) looks for the narrowest bracket
about a foot whose ends' residuals are proved of two signs. It starts at one unit in the last
place and doubles, up to `BRACKET_TRIES` (48) times, and does so again about the refined foot. Over
a box where the foot moves, no bracket narrower than its travel can be proved. So each of those
tries climbs the symbolic ladder and comes back with nothing. A travel of 1e-3 costs some 40 tries,
twice.

**What it costs.** It is nearly all the time of a sketch with an ellipse arc over a box. One leaf
of the drive, unoptimised build, PR 11866 in:

| sketch, `s` within 1e-3 | today | with the guess below |
|---|---|---|
| half ellipse on upright walls, floor moves | 10.6 s | 0.7 s |
| the same, its height moves | 18.8 s | 0.9 s |
| straight sides and two half-ellipse ends, length moves | 22.7 s | 0.9 s |
| a spike under an elliptic roof (at 1e-6) | 57.6 s | 2.8 s |

The one foot looked at most closely took 80 tries and 4.9 s.

**Tried in a scratch worktree, and not run against any suite: start at the width that the
residual's own box asks for.** The residual's half width at `t`, over the speed squared, is how far
the foot moves. Start at the first power of two past it. Where that proves, go down while it still
does; where not, go up as today. The tries over the first, second and third drives above, each at
three widths of box, fell from 1,318 to 88 for the straight-sided shape and from 871 to 53 for the
half ellipse. Every drive that ended both ways had the same leaves certified and refused.

It gives the bracket that today's search gives wherever every width past a proved one is proved
too. That is not so of the widest, which can reach past the next root.

**As built, and compared with the search from one unit up.** Both ran on every bracket that the
`ci` suites of `geom`, `geom-brep`, `profile`, `sweep` and `topo` ask for, 13,055 of them, and no
bracket differed. The tries fell from 138,085 to 25,653. `editor-core`'s fast suite asks for none.
The drives above now take 0.5, 0.7, 0.9 and 2.6 s, unoptimised, with the receipts they had.

A search that proves no bracket stops early in two cases. Where the residual's box is wider than
the widest bracket reaches, that bracket is the one try. Where the candidate is a held end with
the residual's sign open there, every bracket ends at that place, so the sign is asked once.
**Left:** a held end whose sign is decided, with no root beside it inside the hold, still tries
every width. Where one was looked at, in `geom-brep`, the plain intervals decided every try.

**Before it:** a search that proves no bracket at all, which spends all 48. The sketch of
a plate with a half ellipse let into it has 12 such searches in three drives, some over a second each.

`work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`
has this loop too, for what it leaves on the record.

**Done when** a foot that moves over its box takes a handful of tries, with the brackets of today,
and a row counts them.
