---
id: a-moving-foots-bracket-is-found-by-trying-every-width-from-one-unit-up
kind: issue
title: Over a box, a foot's bracket is found by trying each width from one unit up, and forty of them climb the symbolic ladder to no answer
status: closed
opened: 2026-12-27
closed: 2027-01-02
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

That guess alone is not enough, as the reviews of PR 11952 showed. Near a centre of curvature the
slope at a place says nothing of the slope beside it. So the search could start past the next root,
and then refuse a foot, or close on another.

**As built.** The search rests on the guess only where bounds on the carrier's derivatives prove the
residual's slope one sign across the bracket, so that it holds one root at most (`one_root`). Else
it tries every width in turn. `geom`, `geom-brep` and `profile` ask for 7,430 brackets in their `ci`
suites, and the two searches agree on each, in 25,995 tries for 80,663. The drives keep the time that the
guess gave them.

**Left**, at `a-foots-search-tries-every-width-where-no-bound-holds-its-slopes-sign`: the places where
no such bound holds, and a held end with no root beside it.

`work/attempts/the-foots-gap-the-solid-rays-and-the-pair-walk-try-readings-in-turn-outside-the-reader-door.md`
has this loop too, for what it leaves on the record.

**Done when** a foot that moves over its box takes a handful of tries, with the brackets of today,
and a row counts them.
