---
id: an-arcs-turn-at-a-corner-is-read-over-its-whole-reach
kind: issue
title: A corner reads the turn between two arcs over their whole reach, past the radius they bend at
status: open
opened: 2026-12-28
priority: P1
cost: M
---

`star::corner::corner_holds` reads which side of a corner's bound a direction lies on as a turn levered at the lesser of
the two reaches (`pair_arm`). For two arcs that is up to the diameter, where their tangents speak for them no farther
than the radius. An arc of radius `R` and a copy of it moved by `d` stand within `d` of each other all round, and their
tangents part by `d/R`, so over `2R` the corner reads `2d`.

**Measured**: the caps of a rod of radius 1 and of its copy moved 0.5 ε along `z` read `1.0000001 ε` at
`FateRead::WedgeAfterLeaving`, in band. `region_meeting` could not say that the two caps share area
(`a-ball-and-its-copy-moved-within-the-band-exhaust-their-shell-witness-since-pr-11872`). It asks a point well inside both flat
faces first now, and no longer comes to this reading there.

**Who else reads it**, by `boolean::fate::corner_holds` or by the star's own:

- the cut's fate, at a corner that a carrier passes and at a straight run (`boolean/fate.rs`);
- `boolean::overlap`, for half a turn at a cut on both outlines, where no point well inside shows shared area: a curved
  face, and two flat ones that only touch;
- the slit's reading of a ray at a pinch (`boolean/slit.rs`).

So the same loss may be had wherever a round rim meets a corner. The pose above is the evidence, and so is this one.

**One that loses by it now.** A torus (a tube of radius 0.4 about a circle of radius 1.4) against its copy turned by
`ε/3` about a diameter square to the one through its seam, so that its farthest point moves 0.6 ε. Its two differences were nothing before
PR 11872 and refuse `ShellWitnessExhausted` since: the shell asks whether two of its walls share area, and the corner
between two of the great circles reads one order down, at `FateRead::WedgeBend`, `(κ − κ_b)·û·l²/2` over the reach
`l = 2R`: 1.2 ε for 0.6. Its union and intersection refuse on the same 1.2 ε before that, then as now, at
`SectorPairRead::RunsIntoBend`. That is 2 operations of 576 in a drawn family of eight solids turned by a hair.

`geom_brep::within_carrier_bend` is the arm that such a reading wants. "No farther than it bends" is spelled there, in
`curvature_lever_arm`, `min_radius_of_curvature` and `tighter_bend`, and at the join's `within_its_bend`: one home would do.

**Done when** the turn between two arcs at a corner is read no farther out than either bends, or a reason stands at
`corner_holds` why its readers need the whole reach.
