---
id: main-red-a-thin-slabs-loose-faces-spend-the-run-cuts-since-pr-9890
kind: issue
title: "Main red (slow set): a mirrored thin slab's loose pair spends its run cuts where a bracket is pinned, in both slab tests, since PR 9890"
status: closed
opened: 2026-12-23
closed: 2026-12-23
branch: embed/thin-slab-spends
priority: P1
---

## Finding

Two rows of `sweep::all`, both in the slow set, are red on main:
- `a_thin_slabs_end_face_is_read_whole::a_thin_slabs_end_faces_are_read_whole_in_every_pose`
- `a_thin_slabs_end_face_is_read_whole::a_thin_slabs_end_faces_are_read_whole_in_every_pose_at_interval`

Both fail in `the_loose_pairs`
(`crates/sweep/tests/a_thin_slabs_end_face_is_read_whole.rs`), at the
default `ε`, on the same pair:

```
assertion `left == right` failed: loose pair 1 of the slab 1.002 wide reads
Refused(Budget { stop: RunCuts { max_run_cuts: 4096 }, a: FaceKey(2v1), b: FaceKey(4v1) })
```

The row pins that pair as `Loose` (refused with a bracket whose high end is
the pair's true distance). It now reads `Spent` (stopped on its cuts, with no
bracket). The pair is refused either way, so this is a lost reading, not a
wrong verdict.

## The merge

Built and run at opt level 1, on Linux x86-64, with only this file's rows:

| commit | | both rows |
|---|---|---|
| `68b1458c85` | PR 9896's merge | pass |
| `53596a168e` | PR 9890's merge, "a moved body's trim is placed at its own error" | fail |
| `c1f5d9078f` | main, 2026-12-23 | fail |

Other pull requests merged between the first two, but in the sources of the
kernel crates (`geom*`, `topo`, `profile`, `sweep`) they change one line each
in three files: two doc comments and a test module. The nightly on
`d35fffba5b` (2026-12-23), which holds neither merge, passed both rows at the
default `ε`. They were not run here at the other `ε`.

The pair is a mirrored slab's, so PR 9890 changes how its trims are placed:
they were read at the band and are now read at their own error. Why that
costs this pair its bracket is not traced.

A pull request's hosted checks run only the slow rows it adds or edits, so
none showed this. Found by EMBEDGATE's lane on PR 9990.

## Traced (2026-12-23, `embed/thin-slab-spends`)

**The cuts are the cell loop's** (`read_to_face`,
`crates/topo/src/clearance/part_distance.rs`), after the projection and the
placement have both declined. PR 10051 (at `09db40675f`), which reads
`by_feet` in place of `by_placement`, makes the same cuts on every pair here.

**They bring it nearer.** The pair is valid, 0.4% past the band. Its height
over the cap's plane is the band to rounding, so only the slant of the gap
parts it. The loop read the edge as its axis-aligned box, which in a
generic pose is as thick as the piece is long, so the slant shows only on
pieces a few hundredths of the band long. There both halves of a cut read
past the band and the cut pays. With 40 000 cuts and no stall, all 18 `f64`
pairs asked (three widths, mirrored, turned and extruded turned) clear;
two of them were seen to take about 16 100.

**What PR 9890 changed is the order.** With a moved body's stops read at
the band, the six mirrored `f64` pairs reached 256 idle cuts in a row after
714 to 2 424 cuts, and stalled with a bracket. At the trim's own error some
cells are decided inside, the paying cuts fall elsewhere, and four of the
six run on to 4 096. The stall had come early on a reading that was getting
somewhere. A body at rest does the same: the slab `1.1·K·ε` wide, extruded
turned, spends its cuts on `1v1`/`6v1`, and no row asked it.

## The bracket, whichever way a reading stops (PR 9959)

A part's spent budget carries its bracket (`EngineRefusal::BracketBudget`),
and this pair's was `[9.9999993e-9, 1.00404e-8]`: its high end is the pair's
true distance. That holds for any part that still spends its cuts; these
pairs no longer do.

## Mended

`part_gap` (`crates/topo/src/clearance.rs`) reads a straight piece as the
hull of its two ends' enclosures (`Stretch::extent`), which holds it, in place of
its box. Every one of these pairs is `Embedded`, at both scalars and the
three `ε`, in at most 306 cuts and 33 ms where each took about a second. So
the test pins no bracket on them, and asks for `Embedded`; the brackets it still
pins, of pairs at the band's edge, are held to the distance itself. The bracket was
the reading's weakness, as the test's own comment said.

It reaches any straight part beside a plane face whose cells the region does
not decide. The ends' hull lies in the box, so along each direction the gap
read is no less, to rounding. A curved piece is read as its box still.
The unit-long prism of
`a-part-past-the-band-beside-a-plane-faces-trim-by-less-than-eps-refuses-when-turned`
still refuses.

**Mutants**, at ε 1e-9 and 1e-6 (a local build, not committed): the piece
read as its box, and the plane part read as nothing, each turn both slab
rows and the extruded one red.

Five rows of `part_distance` hold the reading itself, at the three ε: a line
alone is read as its ends (an arc and a cornered degree-one spline read as
their chords are red), and a turned segment 9 and 11 ε from a trim, on both
sides of the plane and beside two opposite edges, has a gap never past its
distance and within a hundredth of it (red with the piece read as its box,
and with the gap read a third too far);
a segment at a slant is as near as its nearer end, whichever that is (red with
either end alone); and an arc's gap is never past its bulge (red with the arc
read as its chord). Two of them hold what `read_to_face` hands the gap: a
segment 0.045% past the band by its slant alone is clear at `f64` (red with the
box asked there), and the segment at a slant is red with either end alone there.

**The longest idle run before a cut that paid**, on these pairs asked alone at
ε 1e-9: 38 cuts at `f64` and 64 at `Interval`, in readings that clear within 306.
