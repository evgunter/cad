---
id: a-wall-that-the-neutral-plane-misses-cannot-be-drafted
kind: issue
title: A wall that the neutral plane misses cannot be drafted, such as a boss raised above the parting plane
status: open
opened: 2026-12-26
priority: P1
cost: M
---

`topo::draft_faces` refuses a wall that the neutral plane does not cross
(`DraftError::PivotMissesWall`, `crates/topo/src/draft.rs`, in `turned` for
a plane wall and `tapered` for a cylinder;
`draft_round_walls::a_neutral_plane_past_a_bar_refuses`). An ordinary part
wants one drafted: a boss that stands on a plate, a parting plane at the
plate's underside or its middle, and every wall drafted from that plane.
Today the boss's walls refuse, flat and round alike. The way past is to
draft them apart, with the neutral plane at the boss's foot, which gives a
boss that is larger at its foot than the one asked for.

**The drafted surface is just as well defined there.** The hinge of a plane
wall is the line that its plane, run on past the wall, meets the neutral
plane in, and the wall turns about that line. A cylinder run on meets the
neutral plane in a circle, and the cone is the one through it. Both are what
the code computes already. Only the refusal stands in the way.

**What it breaks to lift it**, by reading the code:

- a wall away from its hinge moves everywhere, so nothing on it is held
  fast. A boss's foot slides over the plate, and a rim that the wall shares
  with a face that holds can leave that face. The readings of a drafted
  body ask this already, and have been tried only where the hinge is on the
  wall;
- a wall's lever is its reach from the hinge (`arm`), so with a plane
  far below it a small boss's angle is decided by the distance to the plane
  and not by the boss's own size;
- the angle's sign is told by which side of the hinge the wall is on, and
  `PivotGap` in the band is undecided where a neutral plane touches a wall's
  end. Neither may turn on whether the plane crosses;
- `DraftError::RunsOut` names a height from the neutral plane, and
  `draft::stood_apart` skips a pair by the wedge between a wall's two
  planes. Both hold for a hinge off the wall, and want a row each.

**DR2 of `docs/DRAFT-DESIGN.md` lists "that the pivot line crosses the
wall" among the things that a draft refuses on.** Serving this takes that
out, so the page's change goes to Ev with it.

M by the readings above: the refusal goes, and the work is the rows for it,
flat and round, above and below, against closed-form volumes at three ε.
