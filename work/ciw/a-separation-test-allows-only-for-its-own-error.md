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

**Done**, for a pair of faces on a plane, a cylinder, a sphere or a torus: 2ε a
face (`census/face_pair.rs`, `face_own_error`).

| test | what it decides | PR |
|---|---|---|
| `SolidSeparation` | whether two solids of one operand stand apart, the first rung of `SolidPairs::read` | 11734 |
| `Separation::apart` | which repeated members of a union cannot meet | 11746 |
| the census's cross-solid backstop, `backstop_face_proximity`, both of its readings | whether two solids of a body with a curved face near each other are read apart | 11797 |
| the split's gate and its finish's half-space check, `reach_clears`, `reach_clears_on` | whether the plane misses a face | 11798 |
| the census's same-side pairs, `stand_clear` and `InteriorReading::Separation` | whether two faces that Door 1 leaves undecided, or whose shared area no door reads, stand clear | 11805 |
| `census::unparted`, asked by `boolean/ops.rs` | whether two faces of two pieces that a Boolean joined are parted, or it must ask further and may refuse | 11878 |

A pair with a face of any other kind keeps the sweep's pad there
(`the-solids-separation-keeps-the-sweeps-pad-on-a-cone-and-three-other-kinds`).

**Left**, each with why it stays. Each takes off
`sweep_pad`, 12ε a face. Read again on main `6392ca01cdc` (2026-12-27) from every
call of `sweep_pad` and `sweep_pad_width` in the kernel; the calls not listed here
or below size a box that picks candidates.

| | test | "not shown apart" then | worth it |
|---|---|---|---|
| 4 | the Boolean's operand gate, `reduce.rs`, `first_unsupported_pair` | refuses the operation for a face kind with no arm | not yet: those kinds (a spheroid, a spindle, a fit) are the ones with no derived error |
| 5 | the Boolean's edge sweep and section walk, `reduce.rs`, `ops.rs`, `walk_pairs` | reads the pair exactly | only for a pair whose exact reading refuses; needs an edge's own error too |
| 6 | the glue's `one_carrier::stand`, `census/in_plane.rs`, `point.rs`, `lies_in_face` | asks further readings | with 5: they read edges, and `in_plane` needs its pad past 2ε |
| 7 | the clearance walk's depth gap, `depth_gap::swept` | divides the cells further | cost only, as far as read; `work/embedwalk/the-depth-gap-lives-in-the-census-and-its-pad-is-not-derived-for-the-clearance-engine.md` |
| 8 | the draft's `faces_apart`, `draft.rs`; `FaceReach::past`, `solid_contain.rs` | runs the full pair reading; casts rays | cost only: stays |

`confirm_only.rs`, `decided_apart`, takes off nothing: it calls a recorded
contact stale where the gap is past the band. A contact within ε whose faces are
each read up to 2ε off reads as at most 5ε, inside the band, so no true contact
is called stale. It owes that sentence at the site, and no change.

**The pad as a type, after 4 to 8 and not before.** A pad that only a reader
that proposes pairs can be handed would keep this table from growing. Counted on
the same main: about 77 calls ask for the pad, about 30 of them in tests, and
about 81 lines in 15 files build a box with it. The box builders would take the
type, and so would each caller. While 4 to 8 use the pad to show two things apart,
each needs a named way out of the type, so they move first and the type then needs
none. Whoever takes up 5 or 6 finds it here.

None of the tests in geom-brep takes off `sweep_pad`: `EdgePairPose::Parallel`
takes off its own drift, and the fit pads their fit's error.

**Not in it**: `part_no_deeper` and `reach_not_across`, which are not of
this shape (the log says why), and the choice of which pairs to look at,
where a wide pad costs only time.

**Done** when no such test takes off `sweep_pad`, or a row names each one
that does and why.
