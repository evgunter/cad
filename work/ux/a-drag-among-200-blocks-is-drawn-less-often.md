---
id: a-drag-among-200-blocks-is-drawn-less-often
kind: issue
title: One block dragged among 200 is drawn less often than before the recipe graph was kept
status: open
opened: 2026-12-25
priority: P2
---

## What a person sees

With 200 blocks and a move in every frame, PR 11133 measured 14.3 pictures a
second of the dragged block before it and 11.0 after, and the longest wait for
one 159 and 215 ms (medians of 8). The frames themselves are 3 to 4 ms shorter
since.

PR 11194, which lets a drag's oldest run go on, does not cure it. Its base (main
at cb958c0b50a, with PR 11133 in it) and 81c4f0c568b, in turn, release build, 4
cores, nothing else running, 9 drags of 120 frames each, median (range):

| | every frame: base | with PR 11194 | every second: base | with PR 11194 |
|---|---|---|---|---|
| pictures | 54 (36–59) | 49 (48–58) | 27 (25–31) | 28 (24–31) |
| longest wait, ms | 133 (100–195) | 121 (89–157) | 184 (127–261) | 168 (136–253) |
| median frame, ms | 17.4 (15.4–19.5) | 17.3 (15.7–20.8) | 12.8 (12.0–14.3) | 13.4 (12.1–16.7) |
| longest frame, ms | 36.0 (27.8–67.3) | 49.2 (29.6–68.1) | 32.2 (23.9–53.7) | 35.2 (27.5–63.0) |
| last move to its picture, ms | 65 (50–96) | 73 (54–103) | 53 (44–149) | 75 (47–150) |

The ranges overlap in every line. The two PRs counted pictures by drags of their
own, so 54 in 2 s here is not to be set against 11 a second there.

## Likely causes, guesses both

- The frames are quicker, so each run is given up sooner.
- With PR 11194 the older run's landing is one more index and one more scene to
  hand to the window, in a document where the newest is about to bring its own.
  That would be the longest frame.

## What would help

Time what the longest frame is made of first (`app::drive::drag_rate::many_blocks`
takes the figures). If it is the landing, one that changes nothing in the picture
need not be made.

## Read 2026-12-26 (nothing run)

Does the landing of an older run that changes nothing get skipped already? In
part. `fill_in` (`crates/viewer/src/session.rs`) answers `Stale`, with no new
index, where it has no news. But its test of news is by run: a node that the
landed run still owes, has a body, and was last drawn of an earlier run than
this one. It does not ask whether the result is the very one already drawn.
So of 200 blocks, the ones that a drag does not reach likely count as news
while the newest run still owes them, though their kept result is the same.
Such a landing takes a new part number (`next_part`), and with it a new
`PictureKey`, so an index is asked for. Comparing the result with what the last
body was drawn of would be the narrow repair. The timing of the longest frame
is still to be taken first, as the row says.
