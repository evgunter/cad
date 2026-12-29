---
id: a-sketch-with-an-ellipse-arc-certifies-over-no-box
kind: issue
title: A sketch with an ellipse arc certifies over no box, however narrow: its one leaf is refused as parted, after a minute
status: closed
opened: 2026-12-27
priority: P1
cost: H
branch: ovoid/plane-instance
closed: 2026-12-27
pr: 11916
---

**The document.** One sketch of one loop. Its roof is the upper half of the 2:1 ellipse from `(2, 0)` to
`(-2, 0)`. Its floor is at `y = -1`, from `(-1.5, -1)` to `(1.5, -1)`, with a spike up from
`(±0.3, -1)` to `(±0.3 + s, 0.3 + s)`. The spike's tip stands 0.7 under the roof at `s = 0`, where it builds.

Driven over `s` in ±`half`, ε 1e-9, unoptimised build:

| `half` | leaves allowed | result | time |
|---|---|---|---|
| 1e-6 | 1 and 8 | one leaf, refused `parted`, no split | 61 s, 45 s |
| 1e-3 | 1 and 8 | the same | 60 s, 66 s |
| 0.1 | 1 | refused on the budget | 9 s |
| 0.1 | 8 | stopped at about 160 s | |

No member of the first two boxes, nor of ±0.1, has its spike near the roof. **The same sketch with a half circle for its roof**, its spike
to `1.3 + s`, over ±1: 76.1 % certified, 23.9 % refused as a flip, 51 splits, 2.5 s.

**Where the time goes.** Three stack samples of a wider drive (±1), all in the search for a point's foot on a curve
(`geom::curves::one_foot::search`, under `Span`), in the symbolic tier's reductions.

**Not known:** which two decisions part. The report's reason (`RefusalReason::Parted`) names them and was not
printed. Whether the parting and the time have one cause.

**Done when** the sketch certifies in one leaf at ±1e-3, in seconds.

## Closed (PR 11916)

The sketch above certifies in one leaf at ±1e-3. **Not in seconds**: this very sketch takes 37.6 s
there, and 26.6 s at ±1e-6 (unoptimised, by the review of PR 11916). The rest of the criterion is held by
the row of the foot's search, the first under "What is in the way next".

## The cause

The witness asks of each ellipse arc whether a circle's arc stands in for it, and left what it
asked on the log (`Gate::EllipseRound`, found by the review of PR 11866). A replay takes the form from the record and
keeps an ellipse arc with nothing asked. So the two records differed at every width of box, and no
decision had turned: `Parted`.

An ellipse arc's form does not rest on that answer, since it is exact at every ratio of its
semi-axes (DESIGN `[verdicts.consumers]`). So what was asked stays on the log only where the
circle's arc was taken, and there the replay asks it again (audit row F103). The rows are
`a_choice_and_its_replay_log_alike` (`profile/tests/round_leg.rs`) and
`a_sketch_with_an_ellipse_arc_certifies_whole` (`editor-core/tests`).

## What is in the way next

One dimension moved by `s`, at most 8 leaves. Unoptimised build, with PR 11866 in. The time is one
leaf's at 1e-3.

| sketch | 1e-6 | 1e-3 | 0.1 | time |
|---|---|---|---|---|
| a whole ellipse, `a = 2 + s` | 1 leaf | 1 | 1 | 25 ms |
| half ellipse on its chord, factor `0.6 + s` | 1 | 1 | 1 | 0.7 s |
| half ellipse on upright walls, smooth joints, floor moves | 1 | 1 | 1 | 11 s |
| the same, factor `0.6 + s` | 1 | 1 | 1 | 19 s |
| straight sides, half ellipses for ends, length `3 + s` | 1 | 1 | 2 | 23 s |
| a plate with a half ellipse let into it, and a slant's corner 0.2 over it that moves | 1 | 1 | 1 | 4 s |
| the spike above | 1 | 1 | 8 | 37.6 s; 3 to 5 s \* |
| half ellipse on slanted walls, floor moves | 1 | 256 | none of 256 | \* |
| two ellipse arcs that share corners, one's factor `0.6 + s` | 1 | none of 8 | not run to its end | \* |
| an ellipse as a hole | refused at `f64` | | | |

\* Measured with the guess of the first row below, without which they did not end at
every width. The last two were counted with PR 11796 in too.

1. **Time**: a foot's search,
   `a-moving-foots-bracket-is-found-by-trying-every-width-from-one-unit-up` (`work/scalar`).
2. **A corner whose wall turns, or between two ellipse arcs**:
   [`a-boxed-crossing-is-undecided-because-its-root-is-held-as-two-boxes`](a-boxed-crossing-is-undecided-because-its-root-is-held-as-two-boxes.md).
3. **An ellipse as a hole** is not a box's: validation does not read yet what lies inside a loop
   with an ellipse arc (`ProfileError::EllipseContainmentUnbuilt`,
   `work/cpair/both-planar-ray-walks-share-one-driver-beside-the-reader.md`).
