---
id: an-edge-that-shares-its-line-is-asked-about-again-when-an-end-is-renamed
kind: issue
title: An edge that did not change is refused where it shares its line, since its stretch is said by the names of its two ends
status: open
opened: 2026-12-29
priority: P1
cost: H
---

**What PR 12238 costs.** Where two edges share a line, each says which stretch it
is by the names of its two ends (names README, N2). So a selection of one is
refused, and the person is asked again, after an edit that did not touch the
edge. `main` before that PR finds these edges.

**The counts**, from the edit oracle of PR 10961's review, which judges by
geometry: 750 recipes of box cuts, some with unions, and 5,752 edits. An edge is
counted once for each step that reads it.

| `main` before → the PR | the edge after the edit | count |
|---|---|---|
| takes one part → refuses | in parts (what the PR cures) | 18 |
| right → refuses | **stands as it was** | **110** |
| right → refuses | one edge, other ends | 12 |
| right → refuses | its line is in parts | 9 |

As separate edges in separate edits the 110 are 43, and the 18 are 14 to 16. The
110 by what the name said before the edit:

- **78 stated their ends, and an end was renamed.** Another edge is on the line,
  between the same two faces, before and after the edit in 59, before only in 17,
  and in 2 the script found none. *A scene:* a block 8 × 5 × 3. A first cut takes a
  pocket through it, `x` in `3..6`, `y` in `3..5`. A second, of two tools, takes the
  strip `y` in `4..5` along the back, and a small notch under `x` in `0..1` whose
  wall lies in the strip's plane. The back top edge is in two, and its half `x` in
  `0..3` is selected. The edit puts in another cut by the pocket's own tool, before
  the first. The body does not change, but the pocket's wall is now made by the
  new cut, and the edge ends at that wall.
- **32 had a bare name.** Another edge is on the line after the edit only in 13,
  before and after in 9, and in 10 the script found none. *A scene, run:* a plate
  8 × 5 × 3 and three cuts. Pocket P, `x` in `5..7`, `y` in `0..3`, its floor at
  `z = 1`. Pocket Q, `x` in `1..2`, `y` in `0..3`, its floor at `z = 2`. A groove
  right across, `y` in `2..3`, its floor at `z = 1`. P's front bottom edge is
  selected, and Q is let down to `z = 1`. The groove makes one floor of the three,
  so P's and Q's front edges lie between the same two faces, and P's now says its
  ends.

The ones where the script found no other edge were not read one by one. Some are
names passed on from an earlier step (N1), where there was one.

**Tried, and not taken**: an edge that an earlier step named as a seam counts
another edge on its line only if *this* step made that other edge. If both stood
before the step, an edge that ran along both would be named for the two.

- It saves the scene of P and Q, but few of the counts: the 110 become 95 (33
  separate edges), the 12 become 9, and the 9 stay. None of the 18 comes back.
- The order of the steps then matters: P's edge is found where Q is cut in a step
  before the groove, and refused where Q is cut in the same step or after it. The
  order of a union's members, or of a cut's tools, does not (all six were run).
- It changes what N2 decides, since N2 reads what is shared off the finished body.
  N2 would have to say: an edge that an earlier step named as a seam shares its
  line only with an edge that a later step made there; two edges that both stood
  before a step keep their names through it.
- It is the commit `630ce54f9ad`, in the history of the branch
  `borders/lost-regions-by-extent` and not in its tree. It compiles. The counts
  here are from a prototype of it, and its new row has not been run.

**The question** is another way to say a stretch than by the names of its two
ends, since an end is renamed by what happens at the end and not to the edge.
