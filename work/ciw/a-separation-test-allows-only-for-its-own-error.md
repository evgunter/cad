---
id: a-separation-test-allows-only-for-its-own-error
kind: issue
title: The tests of whether two things are apart move to [verdicts.apart], one door first, then each test's own derived error in place of the shared pad
status: open
priority: P2
cost: H
refs: [9460, 11431]
opened: 2026-12-26
---

`docs/DESIGN.md` `[verdicts.apart]` (Ev, PR 11431): a test of whether two
things are apart takes off a lower bound only the error that it names and
derives, asks whether the rest is past the band, and answers *shown apart*
or *not shown*. The code takes off `boxes::sweep_pad` (Kε + 2ε an item) and
holds the rest against the band again. Sites, numbers and the measurement
are in `work/ciw/log.md`, 2026-12-26.

**Step 1, the door, with today's allowances.** One door in `k_stats` takes a
lower bound on a distance and a named allowance, and asks one-sidedly whether
the rest is past the run's band. `decide_miss` with `Miss::{Shown, NotShown}`
becomes it, and so do the tests that take an allowance off. "Not shown" is
recorded as its own outcome, which no rule of k-lint judges; an invalid number
is still a refusal. Every "shown apart" stays. A refusal at a point that
becomes "not shown" is listed in the PR with what its caller then does.

`decide_past` stays. `[verdicts]` lets "not past K·ε" be decided of a length,
and its callers in `solid_contain` act on it: a ray within the band of an edge
meets the edge. That holds where the number is the distance or an upper bound
on it, and not of a lower bound, whose "not shown" says nothing.

**Step 2, one test at a time.** Derive the error by which the reading may
differ from the true geometry, write the derivation at the site, and lower
the allowance to it. The tests that grant a certificate (`Separation`,
`SolidSeparation`) are argued first, each with its own review. "Two errors
of ε a pair" is a reading of the docs and no derivation. A test whose error
cannot be derived keeps today's allowance and gets a row.
`SolidSeparation` and `Separation` are done for a plane, a cylinder, a sphere and a torus
(`census/face_pair.rs`, `face_own_error`); the kinds left are in
`work/ciw/the-solids-separation-keeps-the-sweeps-pad-on-a-cone-and-three-other-kinds.md`.

**An error that is a solved place's reach** needs more than
`DistanceFloor::less`. A floor held in `T` that is short and past the band's
zero is told as final (`OpenSign::of_a_short_floor`), and one with a reach taken
off can rise on a smaller box. No caller builds one today: every reader of
`ShortFloor::escalate_past_zero` holds an `f64` bound, which is never final. The
one floor in `T`, `within_band`'s, is an `f64` lifted to a point, and its
"not shown" is dropped. The first test that takes a reach off brings a door that
says so (PR 11677).

**Not in it**: `part_no_deeper` and `reach_not_across`, which are not of
this shape (the log says why), and the choice of which pairs to look at,
where a wide pad costs only time.

**Done** when no such test takes off `sweep_pad`, or a row names each one
that does and why.
