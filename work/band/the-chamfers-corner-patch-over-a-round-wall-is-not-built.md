---
id: the-chamfers-corner-patch-over-a-round-wall-is-not-built
kind: issue
title: "blend: a chamfer of every edge of a half-disc plate has no corner patch where one wall is round"
status: parked
opened: 2026-12-25
priority: P1
cost: M
blocked_on: [chamfer-over-an-upright-edge-of-a-round-wall-has-no-strip]
refs: [a-corner-of-three-requested-edges-with-a-round-rim-builds-no-patch]
---

A fillet of all three edges of a corner with a round rim builds a patch of
its ball (`band_round_patch`). The chamfer of the same three refuses today
at its upright edge, `ChamferArmUnsupported`, before any corner is read.
Once that edge has a strip
(`chamfer-over-an-upright-edge-of-a-round-wall-has-no-strip`), a person who
bevels a half-disc plate all over meets the corner itself.

No way round it is known: the uprights refuse alone, and once they build, a
top bevelled after them is the thing to try, as it works for the fillet
where the second size is under half the first.

**What it takes.** The chamfer's patch between three planes is the plane
through the three feet, and each strip meets it in a chord
(`open::planar::corner_plan`). Beside a round wall the rim's band is a cone
frustum, which a plane through its two feet at the corner cuts in a conic
and not in a chord, unless the plane holds the cone's axis. So what the patch
is there has to be read off the definition first: the three bands' own ends,
and what closes them. The reach (`reach::corner_reach`) states the patch's
plane, and `CornerArcs::Chords` its edges.
