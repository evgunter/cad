---
id: a-search-past-a-shared-end-cuts-one-piece-thousands-of-times-over-a-box
kind: issue
title: The search past a shared end cuts one piece thousands of times over a box, because its shares widen at each cut and a cut has no floor
status: closed
opened: 2026-12-26
priority: P2
cost: E
branch: boxfinish/a-search-over-a-box-holds-no-more-than-it-reads
closed: 2026-12-26
pr: 11702
---

**What is so** (main `f53f2eb43b`, ε 1e-9, `Sym<Interval>`). `geom_brep::curve_pair::beside::past_ends` holds a piece as two shares
of its span and cuts it at `l + (r - l)·k`, formed in the scalar. Over enclosures each cut widens the share by the width of both
ends. After some forty pieces the ends' enclosures overlap (`l` 5.6e-10 wide, `r` 1.6e-9, the piece shorter than either), the
"half" is the piece itself, and it is cut again until the budget of 4,096 pieces. Each round writes new expressions, and the
drive's table keeps them all.

The module says that a piece is cut down to a quarter of the spare. Only the arm that halves asks for that floor; the arm that
cuts at a clear point does not.

`curve_face::composite::walk` has the same cut done right: its shares are held as `f64` beside the enclosures (`Piece::shadow`), and
`cut` asks for its floor first.

**Measured** on the pair alone (a line and the arc of radius 0.2 that touches it, one release-built binary a column, 3 GB allowed):

| box | main | shares as `f64` | and the floor on every cut |
|---|---|---|---|
| wall, `[-1.25e-4, -6.25e-5]` | out of memory, 2.7 GB | past 18 s, 152 MB | 0.8 s, 128 MB, not shown apart |
| radius, ±1e-3 | out of memory, 2.7 GB | 11.5 s, 151 MB | 0.9 s, 99 MB, not shown apart |
| radius, ±3e-4 | past 18 s, 2.5 GB | 16.7 s, 182 MB | 0.8 s, 123 MB, not shown apart |
| wall, ±1e-4 and `[-1e-3, -5e-4]` | apart, 0.6 s | apart | apart, 0.6 and 0.9 s |

**The search is of use over a box**: in the cut documents it shows pairs apart that the walk refused, at ±1e-4 and ±3e-4 and
on halves of ±1e-3. So the cure is not to leave it out.

**Done** when the search ends within its stated floor over any box, with every pair that it shows apart today still shown.

## On main `e3c2872b30` (2026-12-26): latent

PR 10556 reads such a pair first by one line through the shared end, and shows this one apart at once at every box above. The cut and the
missing floor are as they were, and are reached by a pair that no line parts. One such pose was tried, a line and an arc that leave
one vertex along one ray, over 45 boxes from ±1e-2 down to 7.5e-6 wide: none stalls, and the dearest takes 5.6 s and 504 MB. So no pose on
that main is known to run out of memory here.

## Closed (PR 11702)

A piece is held as two numbers and is cut only over the walk's floor (`geom_brep::shares::Shares`), in this walk and in the composite's.
The rows are `curve_pair::beside_box_rows`.
