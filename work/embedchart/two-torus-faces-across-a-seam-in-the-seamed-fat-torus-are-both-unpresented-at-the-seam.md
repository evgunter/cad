---
id: two-torus-faces-across-a-seam-in-the-seamed-fat-torus-are-both-unpresented-at-the-seam
kind: issue
title: Two torus faces across a seam edge of the seamed fat torus are both Structural at the seam, so the fat corner bar's seamed spellings refuse once its plane corner is read
status: dispatched
opened: 2026-12-15
priority: P2
cost: M
refs: [a-periodic-charts-two-shared-arcs-one-conic-cannot-confirm-are-read-by-no-run, the-bar-on-the-donuts-meridian-plane-mirrored-refuses-at-f64]
---

## Finding

Found by `embedchart/fat-bar` (2026-12-15, main `ce76702ed2`, census door
on `origin/embedchart/fat-bar-measure` `066183b0de`, dev profile at
opt-level 1). In `germ_plane_torus_spiric::the_fat_corner_bars_lens_is_the_true_body`,
12 of the 24 solids the door refuses are not the plane and torus corner
the periodic both-shared row names. They are two torus faces across a
shared edge that tier 3 classes `Seam`:

| faces | shared edge | solids | exit |
|---|---|---|---|
| `2v5` / `5v3` | `3v1` | 8 (7 and 8 faces) | `Uncertified { Departure }`, `site=refuse`, depth 10 |
| `8v5` / `17v3` | `30v3` | 4 (8 faces) | same |

At the exit both faces are `Structural(Edge(_))` in `present` (a shared
edge whose image no presentation reads), and the carrier arm is barred
(`creased=false`: the edge is a seam). So no separator is asked. The
pair splits to depth 10 before `departure` reaches the stuck pair.

These refusals are the same before and after each probe on the
measurement branch (`TMP_WALLS`, `TMP_RUNCAR`, and both together). So
once the plane and torus corner is read, they are what keeps the
witness's seamed spellings refusing. They were not seen before, because
the plane corner refused first (`departure`'s both-stuck return).

Not traced further: which edge kind the seam is on the torus chart (a
parallel, a meridian, or a wall image), and why no presentation reads
it there. `the-bar-on-the-donuts-meridian-plane-mirrored-refuses-at-f64`
also refuses on two torus faces across their shared edge, and may be a
sibling.

**Reproducer:** the witness above through the census door
(`TMP_GATE=1`, `--nocapture`) on the measurement branch: grep
`TMPREFUSE ... FaceKey(2v5), b: FaceKey(5v3)`.

