# M21 — certified mass, form reading off against on

Tree: `boxfinish/probe-switch-off` (main merged, box arm off). ON =
`BOXFINISH_M16_ON=7`, as M19. Mass is taken off the drive's own final lists
(`certified`, `refused`) at the end of `drive::drive`, one line per final leaf.
The unit is **the root box's volume, one per drive** (the product of each
varying axis's width over the root's); the drive's own measure
(`ParamBox::mass`) is quoted where it reads (it is unavailable on 64 of 17,080
corpus leaves). **Measured** unless marked. Tabulators: `probe/m21/`.

## Corrections first

- The reading does not change the corpus's certified mass at all. What M19
  counted as fewer certified leaves is the same boxes certified at a larger
  size.
- The tilted cut has no real flip in the range driven (every member replay
  equals the witness, M19). Its `FlipCrossing` leaves ON all carry
  `turned=0 structure=0`: a record that parted, no named decision.

## 1. Per population

| population | class | leaves off → on | volume off → on |
|---|---|---|---|
| tour, 4 drives | Certified | 213 → 214 | 2.9526 → 3.9526 |
| | Budget (leaves) | 302 → 301 | 1.0474 → 0.0474 |
| | FlipCrossing | 0 → 0 | 0 |
| `editor-core`, 312 drives | Certified | 694 → 604 | 235.7125 → 235.7125 (+3.6e-7) |
| | FlipCrossing (named) | 411 → 329 | 14.8149 → 14.8149 (+3.6e-7) |
| | Budget (depth) | 49 → 37 | 18.0469 → 18.0469 (−7.2e-7) |
| | Budget (leaves) | 15,432 → 15,432 | 36.2817 → 36.2817 |
| | SliverTerminal | 489 → 489 | 4.3941 |
| | ReadsNoVariable | 5 → 5 | 2.75 |
| tilted cut, half 0.05 | Certified | 16 → 0 | 1 → 0 |
| | FlipCrossing (turned=0) | 0 → 4 | 0 → 1 |
| tilted cut, half 0.1 | Certified | 32 → 0 | 1 → 0 |
| | FlipCrossing (turned=0) | 0 → 8 | 0 → 1 |
| tilted cut, half 0.2 | Certified | 53 → 5 | 0.8281 → 0.1875 |
| | Budget (leaves) | 11 → 0 | 0.1719 → 0 |
| | FlipCrossing (turned=0) | 0 → 13 | 0 → 0.8125 |
| tilted cut, half 0.4 | Certified | 0 → 42 | 0 → 0.5273 |
| | Budget (leaves) | 64 → 9 | 1 → 0.0664 |
| | FlipCrossing (turned=0) | 0 → 13 | 0 → 0.4062 |

- Tour: the whole gain is drive 4 (one leaf, the root): `Budget` off, certified
  on. Drive 1 is identical leaf for leaf (211 / 301). In the drive's own
  measure: certified 2.9383 → 3.9329, budget 1.0401 → 0.0455.
- Corpus, the drive's own measure where it reads: certified 234.5111 both,
  flip 14.5024 both, budget 51.6024 both. 287 drives have the same number of
  final leaves, 15 fewer, 10 more.
- Undecided mass at the budget is the two `Budget` rows; nothing else is
  undecided at the end of a drive.

## 2. The boxes that go from bisect to a flip

Boxes replayed in both runs whose verdict differs: tour 1 of 1,026
(bisect → certified); corpus 78 of 32,389 (43 bisect → certified, 35 bisect →
named flip); tilted cut 70 of 156 (32 bisect → certified, 38 bisect → flip with
no turned decision).

**Corpus, the 35.** Of the 329 flip leaves ON: 297 are the same box as a flip
leaf OFF; 26 are a larger box whose inside was `FlipCrossing` alone OFF
(100 % of its volume); 4 are the same box as a depth-budget leaf OFF; 2 are a
larger box that was 75 % flip and 25 % depth budget OFF. So the refused mass
around each real flip **stayed**: the box refused is larger and the union of
refused boxes is the same parameter set, drive by drive, except in three
drives (`a_planted_flip_refuses_flip_crossing_and_names_what_flipped`,
`containment_fires_when_the_chamber_is_strictly_inside_the_box`,
`the_margin_thin_accounting_is_goldened_bit_exact`) where 1.2e-7 of the root
moves from depth budget to flip: a sliver at the flip that OFF could not
classify within the depth bound and ON names. Certified mass grows by the
remaining 1.8e-7 in two of them. No drive loses certified mass.

**Tilted cut, the 38.** Before, inside them: `Certified` alone (22), `Budget`
alone (15), both (1). The refused set is the offset interval [−0.2, 0.125] at
half-widths 0.2 and 0.4, and the whole box at 0.05 and 0.1, which lie inside
it: one interval at every width. Refused mass with no real flip in it: 3.2188
of 4, where OFF refuses none as a flip (it certifies 2.8281 and stops 1.1719
at the budget).

## Not measured

- One drive-numbering artefact: the test
  `the_certification_width_threshold_is_no_longer_a_fraction_of_epsilon` runs
  drives on several threads and the probe's drive counter races, so its drives
  pair up differently off and on (10 "not found" leaves); its totals are in the
  table, its per-drive comparison is not.
- Mass under the documents' own distributions beyond `ParamBox::mass`; no
  population here declares one that changes the ordering above.
