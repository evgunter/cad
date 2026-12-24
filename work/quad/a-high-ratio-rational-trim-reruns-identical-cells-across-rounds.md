---
id: a-high-ratio-rational-trim-reruns-identical-cells-across-rounds
kind: issue
title: At a 1:40:1 weight ratio the trimmed lane's rounds 0–4 re-run identical cells: trim_cells already cuts 128 pieces at round 0
status: open
opened: 2026-11-30
priority: P3
cost: E
---


Filed from PR 7881's review (reviewer A).

## What

On a (2, 2) rational chart with weights `1 : 40 : 1` along `u` and a
curved `General` trim, `trimmed_patch_face_rounds` rounds 0–4 return
identical cells. `trim_cells`' monotone bisection already cuts the image
into 128 pieces at round 0, so the round's lever (`IMAGE_INIT_PIECES <<
round`) adds nothing until it passes that count, and the rounds before
it spend their work wall re-running the same cells. The flux width does
not move across those rounds.

## Fix

Start the round schedule at the piece count the bisection reached, or
count the bisected pieces into `OuterRule::round_cost`, so a round
narrows or the lane stops.

(2026-12-24) Re-banded P2 to P3: the answer is right, and what is lost is the work of a few repeated rounds on an extreme weight ratio.
