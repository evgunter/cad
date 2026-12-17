---
id: two-torus-faces-across-a-seam-in-the-seamed-fat-torus-are-both-unpresented-at-the-seam
kind: issue
title: Two torus faces across a seam edge of the seamed fat torus are both Structural at the seam, so the fat corner bar's seamed spellings refuse once its plane corner is read
status: closed
closed: 2026-12-17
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

## 2026-12-17 — traced (lane `embedchart/torus-seam`): the extent's whole-turn guard

Re-measured on main `ea522803a2` (census door on
`embedchart/torus-seam-measure`, dev opt-level 1): 253 `Embedded`,
12 refused, every refusal one of the two pairs above, as at PR 9443.

- **The edge.** `3v1` is the seamed torus's inner equator, the
  parallel `v = π`, a closed edge with one vertex (`1v1`); `30v3` is a
  piece of it the op cut. A coordinate line held on the periodic `v`.
- **The exit.** Both faces return `Structural(Edge)` at
  `present_chart_in`'s `Unplaced::NoSheet` arm: `placed` has no sheet
  for `v`, because `face_extent` reads `Extent::Unknown`, because
  `Boundary::extent` is `None` (`closes = true`).
- **Why the extent is `None`.** Each face's outer loop closes in the
  chart through the meridian seam: the two equators, the seam's two
  uses at `u = 0` and `u = 2π`, and the bar's cut curves between them.
  Its hull spans a whole turn of `u` on the seam's iso rows. The cut
  curves are box-read rows (no coordinate line), each under `0.11` wide
  in `u` (`0.32` on B5′). `clearance::extent_of` drops any hull that
  wraps while the loop holds such a row (`wide && wraps`), so the
  extent is lost whole, `v` with it (`[0, π]` on `2v5`, `[π, 2π]` on
  `5v3`).
- **The carrier arm's bar is a soundness guard, not a missing arm.**
  The two faces are one torus: each one's carrier vanishes on the
  other, so no carrier parts them at any order. They are owed a
  reading from their presentations, which the missing sheet blocks.

**Probe** (`TMP_EXT` on the measure branch `540aee9650`,
`extent_of` only). `wide` is narrowed to a wide row whose own hull
spans a turn of a periodic axis (`wraps` of that row alone; a row
whose own hull does not certify counts as spanning), so the helix of
`a_helix_a_whole_turn_long_gives_no_extent` still gives no extent.
Measured locally, dev opt-level 1:

- the fat bar: 253 `Embedded` / 12 refused → 265 / 0;
- `topo` lib, `--profile ci`, probe on: 4155 passed, 0 failed;
- `a_notch_above_the_ball_on_a_torus_answers_typed_or_at_its_closed_form`,
  the gate-landing blocker on EMBEDWALK's row below, the same shape on
  `3v1 × 4v1`: probe off, 5 solids `Refused(Budget { Pairs })` before
  a 280 s cap; probe on, it passes in 75 s, 228 asks `Embedded`, none
  refused;
- not run: the tour walk, the rest of the census, other eps rows.

**Why the narrowing reads sound** (by inspection, not proved). A
row's box is a hull of its continuous lift, and an end-read row moves
monotonically between its ends, so a row narrower than a turn on an
axis cannot wind it. A hull that wraps then wraps on rows read
exactly. `face_extent` leaves a whole-turn periodic axis free (a
superset), and `injective.rs` is the one reader of
`Boundary::extent`. **Not checked**: several rows, each under a turn,
that wind together in a loop that does not close. The hull is then
taken, and `face_extent` leaves both periodic axes free
(`closes = false`), where today the face reads `Unknown`.

**Where the fix lands.** The site is `clearance::extent_of`, which is
EMBEDWALK's. The shape is EMBEDWALK's open row
`a-coordinate-line-on-a-face-of-unknown-extent-is-unplaced`, whose
2026-12-05 section measured these same twelve asks. Parked on it.

## 2026-12-17 — closed (lane `embedchart/seam-extent`)

On the user's ruling, EMBEDCHART lands the fix in `clearance.rs`.
`clearance::extent_of` now drops a hull that wraps only where a row
that is no coordinate line spans a turn of a periodic axis by its own
hull (or its hull does not certify). The fat bar's twelve seamed asks
read `Embedded`. The witness is
`clearance::extent_rows::a_seamed_loop_notched_by_a_curve_keeps_its_extent`.
EMBEDWALK's `a-coordinate-line-on-a-face-of-unknown-extent-is-unplaced`
is theirs to close, together with its notch gate-blocker
(`a_notch_above_the_ball_on_a_torus_answers_typed_or_at_its_closed_form`).
