---
id: a-body-releases-by-the-outline-of-its-shadows
kind: unit
title: topo::releases_along decides every body whose shadows are bounded, by whether two of them overlap
status: open
opened: 2026-12-26
priority: P1
cost: H
parent: a-body-is-certified-to-release-along-a-pull-direction
---

`topo::releases_along` (`crates/topo/src/release.rs`) answers by two
arguments: all that leans one way is on one convex surface, or a line
beside a fold or across a hollow leaves the material and enters it again.
Every other body is `Release::NotDecided`: a box drafted both ways from a
parting plane, a mushroom across its stem, a level slot, two towers of
which one overhangs the other, a ramp of over one turn, a ring
(`a_body_releases_along_a_pull.rs`, in `crates/sweep/tests/`).

What decides them is position. The shadow of a face is its projection
along the pull. A body releases exactly when the shadows of the faces that
lean with the pull do not overlap, and none of them doubles on itself.

## Owed

1. **Refute by any pair.** The search (`Search::undercut_at`) proves its
   line wherever it was found, so a face that leans with the pull can be
   read against every face that leans against it, and not only the ones it
   folds with. That refutes the slot, the towers and the ramp.
2. **Prove by parting pairs.** Two shadows whose ranges along one direction
   square to the pull overlap by `d` share no disc wider than `d`, and the
   widths of all pairs add up (a disc that strips cover is no wider than
   the strips together). `Cover::range_along` bounds the ranges for every
   kind, and the directions to try are square to the projected edges. That
   proves the box drafted both ways and the mushroom across.
3. **Shadows with holes and notches**, which no direction parts: the two
   outlines are read against each other in the plane square to the pull.
   A step's two outlines run along one line there by construction, so
   touching has to read as apart.
4. **A torus's shadow on itself**, along its axis and off it.
