---
id: quadrature-setup-is-re-derived-per-round-window
kind: issue
title: a certified face lane re-derives its round-independent setup on every round window
status: open
opened: 2026-09-12
priority: P3
cost: M
---


## The finding

PERF-6 made the certified face lanes enterable over a `RoundWindow`
(`crates/geom-brep/src/props/quad/run.rs`), so tier 3's check 7 can stop at
the round its sign settles and a caller wanting the number can continue
from there. The ROUNDS compose exactly — a face run as `0..=k` then
`k+1..=...` evaluates the pieces an uninterrupted run evaluates, once
each, which `crates/sweep/tests/sign_walk_plus_v.rs` counts through
`k_stats` (`gate + refine == one`).

What does NOT compose is everything a lane does BEFORE its round loop.
A window enters at the lane's front door, so each entry re-derives that
face's round-independent setup:

- `nurbs_patch_face` (props/quad/patch.rs, the block before its loop): the
  derivative grids `su`/`sv`/`suu`/`svv`, the global second-derivative
  hulls, the interior-knot lists, the position-magnitude bound, and
  `last_round_width_lo` over the schedule's LAST round's cut lists;
- `rational_patch_face`: the same, plus the homogeneous nets, the
  per-block hull grid and the `w`-uniform-in-v decision;
- `cylinder_cut_face`: the least of the three — its per-round work is
  the whole of it.

Measured (release, 4 vCPU, medians of 3): gate-then-continue is
1.3-1.8x one measurement in wall time (1766 vs 969 ms at `1e7*eps`;
3457 vs 2662 ms at `1e9*eps`) although the piece evaluations are
identical. That is the setup being paid twice, and it is paid once per
WINDOW, so a body whose sign settles late pays it once per round.

Against the two full quadratures a gate-then-measure caller used to
pay, 1.3-1.8x is still a saving. It is not the saving the composition
argument promises.

**WHICH BODIES PAY IT — the regime, because one number reads as all
of them.** The factor above is what a certificate that stopped
PART-WAY costs. A certificate whose `settle` never accepted runs the
schedule to its end, leaves no face open, and its continuation
re-enters no lane at all: gate-then-continue is then 1.0x one
measurement and the whole second quadrature is saved. Both regimes are
in the tour (PR 2440's measurement, release, 4 vCPU, medians of 3, at
eps = 1e-9):

- polynomial walls, sign undecided to the end — 14 measurable bodies
  of the tour's 61 tier-3 stops: gate 3.048 s, measure 3.034 s,
  gate+continue 3.053 s. The door is 1.00x one measurement and the
  pair's 1.99x is all saving.
- rational walls, sign settled early — the round-spout teapot
  (`demos/teapot-round-spout`): gate 11.49 s, measure 18.13 s,
  gate+continue 29.78 s. The door is 1.64x one measurement, inside
  this item's band, and the saving against the pair is NIL (0.99x).

So the consumer-visible saving is a property of the body's schedule,
and closing this item is what would make it unconditional.

**How many faces pay it, measured** (PERF-11, release, 4 vCPU under
the slot, medians of 3, the setup term read at ONE thread as
`gate + continue − one measurement`, where the two doors are not
competing for workers):

| body | faces | open | continuation @1t | setup term | share |
|---|---:|---:|---:|---:|---:|
| arc loft @ 1e11·eps | 6 | 0 | 0.0 ms | — | — |
| `loft_prism` | 6 | 0 | 0.0 ms | — | — |
| arc loft @ 1e9·eps | 6 | 1 | 2169 ms | 493 ms | 23% |
| arc loft @ 1e7·eps | 6 | 1 | 685 ms | 680 ms | 99% |
| `quintic_prism` | 6 | 4 | 8005 ms | 639 ms | 8% |

And over the tour's 61 tier-3 stops, the census of what a continuation
actually resumes: **58 leave no face open at all**, two leave two
(`tiltedcut_above`/`below`, 2.4 ms each) and one leaves eight of ten
(`teapotspout`, 15.3 s — the whole of the tour's continuation cost).

So the regime split this item already states holds, and the share of
the continuation this item would remove runs from 8% to 99% depending
on how much schedule the open faces have left. PERF-11 divided the term
by the pool width instead of removing it (the continuation resumes its
open faces as an indexed parallel map): on `teapotspout`, through the
tour, 16.2 s → 4.1 s at four threads, while at ONE thread the same
body is 14.2 s → 14.7 s — the width is the whole of the saving, and
this item's term is untouched by it. A body with ONE open face gets nothing
from that width and is exactly this item's subject — the arc loft at
1e7·eps, 99% setup, unchanged at any width.

## What a fix is

A per-face prepared object the lane builds once and rounds read from —
so `RoundWindow` addresses rounds of a PREPARED face rather than
re-entering the lane. The natural shape is the one the round loops
already imply: everything above the loop becomes the constructor,
`round(r)` becomes the method, and `SignCertificate` holds the prepared
faces rather than re-flattening the body's loops.

Cost to weigh before it moves: the prepared object holds per-face
grids and hulls for every face of the body at once, where today one
face's setup is live at a time.

## Not in scope for a fix

The `cylinder_cut_face` lane, which has no meaningful setup, and the
exact per-span arm of `nurbs_patch_face`, which answers before any
round runs and is entered at most once per face by construction.

## More callers pay it since ATREST-3 (2026-09-24)

ATREST-3 (PR #3191) moved tier 3′ onto the same sign-level walk, so
`validate_pseudomanifold`, its certificate forms and `contact_marks*`
now enter the lane one round window at a time, and `step-import`'s
`gate3` — the production import path — continues the gate's
certificate with `refine_to_target()` for the enclosure it ships. So
every import of a body whose sign settles before its target now pays
the setup twice where it paid one reporting read. Measured on the
`tcost_k3_certificate` arc prism at `5e7·ε` (13 quadrature verdicts,
sign settled after 8): gate + continuation ~36 s against a reporting
read of ~18–23 s on a loaded 8-core box, CI's opt-level 1 — one run
each and noisy, but the direction is this row's mechanism. Bodies
that converge in round 0 (every NURBS-walled `step-export` fixture the
unit measured) leave no round open and pay nothing extra. The
per-caller priority this row carries may want re-reading with the
import path in the set.

2026-09-24 (ATREST-3 fix pass): the general mechanism, stated once —
a face pays one setup for every round window it is entered with
before its solid's sign settles, plus one more for the continuation
if a caller then wants the number. Tier 3′ (every
`validate_pseudomanifold*` and `contact_marks*` door) and `gate3` now
carry it, so it is on the production import path; a body whose every
face converges in round 0 pays one setup, as before.

## Per walk step, since the widest-first walk (QUAD, `quad/widest-first`, 2026-11-29)

`topo::props::walk_set` now re-enters a face's lane once per batch that
holds one of its units, and a resolution is walked rather than run over
each face's whole schedule, so a resolution measurement pays the setup
once per step its faces are refined in, where it paid it once. The
rectangle lanes skip their area pass on a read of some cells, which was
most of it: a whole 9×9 conic half band (`R = 24`, `r = 6`, rational)
reads one cell in 2.36 s with the pass and 0.60 s without, release, one
thread. The whole-band walk to 1.024 µm takes 8 steps and 29 s, the
same walk over its 162 tiles 38 s
(`crates/topo/tests/a_conic_torus_whole_and_as_tiles_spend_alike.rs`).

## Merged from `the-rectangle-lanes-re-derive-their-area-pass-on-every-window-entry` (2026-12-24, tracker clean-up)

**The area pass is part of the set-up.** `rational_patch_face` builds its refined nets, measure quotients, hull blocks, area blocks and the whole area pass (`area_midpoint_taylor`) on every entry, and `nurbs_patch_face_rounds` its area pass and block hulls. The area is a function of the face alone.

On a 9 × 9-span conic wall, release: set-up 0.18 to 0.20 s and area pass 0.47 s per wall per entry, at 16 area cells a span, two entries a wall. The file for it is `the_conic_quarter_elliptic_tube_answers_a_bracket_holding_pappus` in `crates/step-import/tests/a_conic_quarter_torus_measures_a_bracket_at_the_wall.rs`.

The waste one level up, between the questions asked of one body, is `work/quad/each-question-re-derives-a-trimmed-faces-setup-and-first-round.md`.

Band P4 → P3 (2026-12-24) with the merged row, which was P3.

## Counted on lofted walls after a cut (LATHE, `lathe/spline-repeats`, 2026-12-24)

Asks for a trimmed rational wall's set-up (`props/quad/trimmed.rs`,
`Chart::of`) against the distinct questions, a question being the net and
the trim box. Release, one run each, seconds inclusive:

| body | operation | asks | distinct | set-up | the whole |
|---|---|---|---|---|---|
| lofted circle to circle, notched | the measure | 10 | 2 | 0.29 s | 0.6 s |
| the same, pocketed | the measure | 12 | 2 | 0.31 s | 1.6 s |
| the lily's leaf with its stem | the union | 6 | 2 | 3.0 s | 81 s |
| the same | the measure | 12 | 2 | 5.9 s | 9.8 s |

So on the leaf, whose two walls have many spans, five sixths of the set-up
is a repeat, and it is half of the measure. The bodies are
`crates/sweep/examples/loft_probe.rs` on `lathe/loft-probe` (`circ2`,
`lily`).

**Proposed: P1** (LATHE, 2026-12-24), for this row's owner to decide. A
Boolean on a spline wall and the measure of its result are slow, and this
set-up is 5.9 of the 9.8 s of the leaf's measure, asked 12 times for 2
distinct questions.

## The area pass is out of it on the rational lanes (LATHE, 2026-12-27)

`CellRounds::Each` reads no area, so a rectangle face reads its area on its
first reading and never in a later window, a face of one span included. The
trimmed lane forms its area bounds only where it holds no settled area. A wall
whose weights stand still along `v` has no later window at all (`Strips`,
`props/quad/rational.rs`). What stays is the rest of the set-up: the refined
nets and the measure quotients on the rectangle lane's composite walls, and
the chart's grids on the trimmed lane.
## Since `quad/area-refines` (2026-12-26)

A face's area is held between a walk's entries and read once (`FaceArea`), so
the area pass is out of the set-up. A read that refines the area still builds
the net's grids again, and the quotient statement of each knot-span cell that
it touches, neither of them charged: a prepared face would hold those too.
