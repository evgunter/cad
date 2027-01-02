---
id: a-cut-through-with-many-regions-grows-eightfold-per-doubling
kind: issue
title: A cut through a plate with a tool of many pieces grows about eightfold for each doubling of the pieces
status: open
opened: 2026-12-26
priority: P1
cost: M
---

Found by a review of PR 10225, which lets one profile bound several
regions, so that a word is one sketch, one extrude and one cut.

## What

A plate cut through by one tool of `n` separate square prisms, standing on
a grid (release build, on a machine shared with other work, so read the
growth and not the seconds):

| squares | extrude the tool | engrave (a cut part way) | cut through |
|---|---|---|---|
| 50 | 0.067 s | 1.1 to 1.7 s | 6.7 s |
| 100 | 0.14 s | 7.4 to 7.6 s | 54.7 s |
| 200 | 0.27 s | 60 s | not run |

Both cuts grow about eightfold for each doubling, which is a cubic cost.
Past about 100 squares, one cut with them all is slower than a hundred
cuts one after another (7.4 s against 5.1 s for the engraving). The
extrude grows in step with `n`.

Where the time goes was not measured. Two rows here are near it, and
neither holds the cubic growth of one cut:
`a-glued-pair-reads-every-ring-of-its-two-faces` and
`a-chain-of-cuts-re-checks-the-whole-body-at-every-cut`.

## Why it matters

A line of text is tens of letters, and a page of it hundreds. This blocks
nothing that builds today, but it is what a page of text waits for once
`work/newverbs/a-sketch-holds-text-in-a-font-that-the-document-carries.md`
lands.

## Done when

The cut through 200 squares grows no faster than the square of their
number, against a count that does not depend on the machine.
