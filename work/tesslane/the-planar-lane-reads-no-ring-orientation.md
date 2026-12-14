---
id: the-planar-lane-reads-no-ring-orientation
kind: issue
title: The planar lane reads no ring orientation: a renaming copy of the chart lane's rule, and invalid loops that mesh or refuse under the wrong words
status: closed
opened: 2026-12-08
priority: P1
cost: M
refs: [8771]
branch: tesslane/one-home-for-the-ring-rule
closed: 2026-12-14
pr: 8777
---


Found by the two reviews of `a-hole-inside-an-outer-chords-lens-is-filled-and-nothing-refuses` (PR 8771, 2026-12-08). Each witness below is the reviewer's; "ran" and "read" are as the reviews say.

## What

The chart lane refuses loops wound against each other up front: `trimmed::trim_orientation` reads every ring's signed area against the outer loop's and refuses `TrimLoopOrientation`. The planar lane (`planar::triangulate_chart`) has no such read. PR 8771 gave it a partial one by the back door: where the new fill check (`region::require_fill_bounds_face`) fails and some ring's `shoelace2` sign equals the outer loop's, the refusal is renamed `TrimLoopOrientation`. That is a second spelling of the ring rule, declared at the copy site ("read by the same rule"), and it differs from the first: it runs only when the fill check has already failed, and it ignores a ring of no area where `trim_orientation` returns `Ok(None)`.

## What it leaves (planar lane, loops no valid face has)

- **A ring wound with its outer loop and lying outside the outer polygon meshes.** Its sides have the fill on the same hand as the outer loop's, so the fill check passes; the mesh has the outer polygon's area plus the ring's (the first review's witness: a square of area 16 and a unit ring outside it, area 17, ran on the PR's first head).
- **A ring of no area** (first review, F6): read, not run.
- **A clockwise island inside a clockwise ring inside a counter-clockwise outer loop refuses `ChordedLoopsDoNotBoundFace`**, whose words name δ as the lever, and no δ cures it (delta review, M3: ran on the first head, the renaming's condition read on the last).
- **The two lanes answer one input differently:** a ring wound as an island inside a hole meshes on the planar lane and refuses `TrimLoopOrientation` on the chart lane (delta review, S2). No valid face has a ring inside a ring.

Whether a body from the kernel's own doors can carry any of these was not established; they were built as bare charts in `planar`'s unit rows.

## Also read

- The renaming reads orientation by `shoelace2`, which `shoelace2-sums-about-the-chart-origin-so-a-thin-face-far-up-a-chart-can-read-the-wrong-orientation` records as able to misread a thin loop far from the chart's origin: a small valid ring in a lens, misread, would be told its loops contradict each other (delta review, N1: not built).
- On the chart lane the fill check runs after the fold and correction rounds, so a face it will refuse pays for every round first and can refuse under a round's own name instead. Its verdict depends only on how the chorded polygons nest, which no round changes, so it could be read once on the first attempt and reported at accept, keeping the names as they are (delta review, S6: not a defect).

## The shape of a fix

One home for the ring rule, read up front by both lanes, which makes the planar renaming and its drift go away and turns the first three witnesses into `TrimLoopOrientation`. The rows to hold it: the area-17 ring (today a stated limit in `require_fill_bounds_face`'s doc with no row), and the island in a ring.

## Dispatched (2026-12-08, 05:16Z)

Implementer: the session that built PR 8771 (Opus 5.5, its own cloud session), branch `tesslane/one-home-for-the-ring-rule` from main. **Review tier: single, FULL** (Fable 5.2): the unit puts a refusal up front on the planar lane, and whether it can refuse a valid face (a ring's orientation misread, as `shoelace2-sums-about-the-chart-origin-so-a-thin-face-far-up-a-chart-can-read-the-wrong-orientation` describes) is not something a read of the diff can exclude.

The spec: the ring rule (no ring of a face winds with its outer loop) gets one home that both lanes read before they fill; the planar lane's renaming of a failed fill check goes; what each lane does with a loop of no area stays as it is today and is said at the home. The clockwise island in a clockwise ring keeps the chord words (no ring there has the outer loop's sign) and stays recorded here. Reading the fill check once on the chart lane's first attempt is not in this unit.

## Closed (2026-12-14, PR 8777)

The rule "no ring of a face winds with its outer loop" has one home, `region::require_ring_against_outer`, and both lanes read it before they fill: the chart lane in `trimmed::trim_orientation`, the planar lane at the top of `planar::triangulate_chart`. The planar lane's renaming of a failed fill check is gone. A loop's orientation is `geom_brep::PolygonOrientation::of_polygon`, the sign of the exact area of the polygon its points draw.

Of the witnesses above:

- The ring wound with its outer loop and lying outside it (the area-17 square) refuses `TrimLoopOrientation`; `planar::fill_rows` holds the row.
- A ring of no area reads no orientation. The planar lane fills it as its sides fall (a retraced ring meshes as its square); the chart lane refuses `TrimLoopOrientation`. The two lanes still differ there, on loops no valid face has.
- The clockwise island in a clockwise ring still refuses under the chord words. It is pinned as a row and has its own file with the lanes' other differences on invalid loops: `a-ring-nested-in-a-ring-refuses-under-the-chord-words`.

Reading the fill check once on the chart lane's first attempt ("Also read", second bullet) was not in this unit and is not filed: it is a cost on faces that refuse, not a defect.
