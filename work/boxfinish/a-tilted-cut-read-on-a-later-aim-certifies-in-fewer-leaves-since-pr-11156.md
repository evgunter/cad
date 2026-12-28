---
id: a-tilted-cut-read-on-a-later-aim-certifies-in-fewer-leaves-since-pr-11156
kind: issue
title: A tilted cut read on a later aim certifies in 7 leaves where its row states 16, since BOXFINISH's PR 11156
status: open
opened: 2026-12-28
priority: P2
cost: E
---


## What

`a_tilted_cut_read_on_a_later_aim_certifies_whole::a_tilted_cut_read_on_a_later_aim_certifies_with_the_door_shut_or_open` (`crates/editor-core/tests/a_tilted_cut_read_on_a_later_aim_certifies_whole.rs`, slow set): door shut, ± 0.2, the tilted cut certifies in 7 leaves with 6 splits at every ε, where the row states 16 and 15. Nothing is refused.

Since BOXFINISH's PR 11156 (`bd104e0bf97`, "A join compares no two pairs whose order moves nothing"; green at `0baf723a35c`, after ATTEMPTS's re-pin in PR 11340). Bisected locally by GREEN lane B over main's merges at the default ε. The PR does not mention the row, so it is not re-blessed; the row is pinned at main's reading (GREEN lane B, round 12).

## What would close it

The PR stops a join from recording which of two pairs of ends is the nearer where the order moves nothing, so fewer leaves split on a flip. If that is why the cut now certifies in 7, the row states 7 and 6 with that reason and the pin comes out. If a leaf is now certified that should have been split, mend that.
